// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Single-attempt delivery of generated unary Connect callbacks.
//!
//! Provision destinations on the server. A caller can select an authorized
//! registration, never a URL, authority, IP address, or TLS configuration.
//! The owning application verifies the protobuf acknowledgement and persists
//! its cursor. Retry only after rechecking consent and rebuilding live content.

use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::http::{Request, StatusCode, header};
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use rustls::{
    ClientConfig, RootCertStore,
    pki_types::{CertificateDer, PrivateKeyDer, ServerName},
};
use thiserror::Error;
use tokio::{net::TcpStream, sync::Semaphore, time::timeout};
use tokio_rustls::TlsConnector;
use zeroize::Zeroizing;

const MAX_ACK: usize = 4096;
const MAX_EVENT: usize = 4 * 1024 * 1024;
const ATTEMPT_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_IN_FLIGHT: usize = 16;

/// Serialization selected by the provisioned receiver.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum WebhookEncoding {
    /// Protobuf binary.
    Protobuf,
    /// Standard protobuf JSON.
    Json,
}

impl WebhookEncoding {
    /// Connect unary media type.
    pub const fn content_type(self) -> &'static str {
        match self {
            Self::Protobuf => "application/proto",
            Self::Json => "application/json",
        }
    }
}

/// Failure classes contain no receiver identity, headers, or payload data.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum WebhookErrorReason {
    /// The operator supplied an invalid destination or credentials.
    #[error("invalid webhook configuration")]
    Configuration,
    /// Only bounded unary requests to generated paths are supported.
    #[error("invalid webhook request")]
    Request,
    /// Per-destination capacity is exhausted.
    #[error("webhook busy")]
    Busy,
    /// Delivery may have occurred. Do not advance the checkpoint.
    #[error("webhook timed out")]
    Timeout,
    /// A connection, authentication, or I/O operation failed.
    #[error("webhook unavailable")]
    Transport,
    /// The receiver did not return a successful bounded unary response.
    #[error("webhook response rejected")]
    Response,
}

/// A pinned socket destination with a separately verified TLS identity.
/// Clones share admission capacity and TLS session state.
#[derive(Clone)]
pub struct WebhookEndpoint {
    address: SocketAddr,
    server_name: ServerName<'static>,
    authority: String,
    connector: TlsConnector,
    capacity: Arc<Semaphore>,
}

impl WebhookEndpoint {
    /// Bind an operator-approved IP and server name to dedicated mutual TLS credentials.
    /// Use one registration per trust boundary. No DNS, proxy, redirect or
    /// caller-supplied HTTP headers participate in delivery.
    ///
    /// # Errors
    /// Returns a configuration error for unusable addresses or TLS material.
    pub fn new(
        address: SocketAddr,
        server_name: ServerName<'static>,
        provider: Arc<rustls::crypto::CryptoProvider>,
        roots: RootCertStore,
        chain: Vec<CertificateDer<'static>>,
        key: PrivateKeyDer<'static>,
    ) -> Result<Self, WebhookErrorReason> {
        if address.port() == 0
            || address.ip().is_unspecified()
            || address.ip().is_multicast()
            || roots.is_empty()
            || chain.is_empty()
        {
            return Err(WebhookErrorReason::Configuration);
        }
        let authority = match &server_name {
            ServerName::DnsName(name) => format!("{}:{}", name.as_ref(), address.port()),
            ServerName::IpAddress(ip) if std::net::IpAddr::from(*ip) == address.ip() => {
                address.to_string()
            }
            _ => return Err(WebhookErrorReason::Configuration),
        };
        let mut config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|_| WebhookErrorReason::Configuration)?
            .with_root_certificates(roots)
            .with_client_auth_cert(chain, key)
            .map_err(|_| WebhookErrorReason::Configuration)?;
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        Ok(Self {
            address,
            server_name,
            authority,
            connector: TlsConnector::from(Arc::new(config)),
            capacity: Arc::new(Semaphore::new(MAX_IN_FLIGHT)),
        })
    }

    /// Deliver an already serialized Connect unary request to its generated method.
    /// A successful response is still untrusted until the caller's generated
    /// client validates the acknowledgement against the outstanding delivery.
    ///
    /// # Errors
    /// Returns a bounded error for local rejection, overload or ambiguous delivery.
    pub async fn deliver(
        &self,
        method: &'static str,
        encoding: WebhookEncoding,
        payload: Zeroizing<Vec<u8>>,
    ) -> Result<Bytes, WebhookErrorReason> {
        let _permit = self
            .capacity
            .try_acquire()
            .map_err(|_| WebhookErrorReason::Busy)?;
        let request = request(&self.authority, method, encoding, payload)?;
        timeout(ATTEMPT_TIMEOUT, self.exchange(request, encoding))
            .await
            .map_err(|_| WebhookErrorReason::Timeout)?
    }

    async fn exchange(
        &self,
        request: Request<Full<Bytes>>,
        encoding: WebhookEncoding,
    ) -> Result<Bytes, WebhookErrorReason> {
        let tcp = TcpStream::connect(self.address)
            .await
            .map_err(|_| WebhookErrorReason::Transport)?;
        let tls = self
            .connector
            .connect(self.server_name.clone(), tcp)
            .await
            .map_err(|_| WebhookErrorReason::Transport)?;
        let (mut sender, connection) = http1::handshake(TokioIo::new(tls))
            .await
            .map_err(|_| WebhookErrorReason::Transport)?;
        // Keep the driver in this future. Dropping a cancelled delivery closes
        // its socket and cannot leave an independent request task running.
        let response = async {
            let response = sender
                .send_request(request)
                .await
                .map_err(|_| WebhookErrorReason::Transport)?;
            validate_response(response, encoding).await
        };
        tokio::pin!(response);
        tokio::select! {
            result = &mut response => result,
            _ = connection => response.await,
        }
    }
}

struct Payload(Zeroizing<Vec<u8>>);

impl AsRef<[u8]> for Payload {
    fn as_ref(&self) -> &[u8] {
        self.0.as_slice()
    }
}

fn request(
    authority: &str,
    method: &'static str,
    encoding: WebhookEncoding,
    payload: Zeroizing<Vec<u8>>,
) -> Result<Request<Full<Bytes>>, WebhookErrorReason> {
    let (service, operation) = method
        .strip_prefix('/')
        .and_then(|path| path.split_once('/'))
        .ok_or(WebhookErrorReason::Request)?;
    let identifier =
        |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !service.split('.').all(identifier) || !identifier(operation) || payload.len() > MAX_EVENT {
        return Err(WebhookErrorReason::Request);
    }
    Request::post(method)
        .header(header::HOST, authority)
        .header(header::CONTENT_TYPE, encoding.content_type())
        .header(header::CONNECTION, "close")
        .header("connect-protocol-version", "1")
        .body(Full::new(Bytes::from_owner(Payload(payload))))
        .map_err(|_| WebhookErrorReason::Request)
}

async fn validate_response<B: hyper::body::Body<Data = Bytes>>(
    response: hyper::Response<B>,
    encoding: WebhookEncoding,
) -> Result<Bytes, WebhookErrorReason>
where
    B::Error: std::error::Error + Send + Sync + 'static,
{
    let headers = response.headers();
    if response.status() != StatusCode::OK
        || headers.get_all(header::CONTENT_TYPE).iter().count() != 1
        || headers
            .get(header::CONTENT_TYPE)
            .is_none_or(|v| v != encoding.content_type())
        || headers.contains_key(header::CONTENT_ENCODING)
    {
        return Err(WebhookErrorReason::Response);
    }
    Limited::new(response.into_body(), MAX_ACK)
        .collect()
        .await
        .map(|body| body.to_bytes())
        .map_err(|_| WebhookErrorReason::Response)
}

#[cfg(test)]
#[path = "webhook_tests.rs"]
mod tests;
