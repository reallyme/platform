// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Single-attempt delivery of unary Connect callbacks and JSON webhooks.
//!
//! Provision destinations on the server. A caller can select an authorized
//! registration, never a URL, authority, IP address, or TLS configuration.
//! The owning application checks the acknowledgement or HTTP outcome and persists
//! its cursor. Retry only after rechecking consent and rebuilding live content.

use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::http::{Request, StatusCode, header};
use bytes::Bytes;
use http_body_util::Full;
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use rustls::{
    RootCertStore,
    pki_types::{CertificateDer, PrivateKeyDer, ServerName},
};
use secrecy::SecretBox;
use thiserror::Error;
use tokio::{
    net::TcpStream,
    sync::{Semaphore, SemaphorePermit},
    time::timeout,
};
use zeroize::Zeroizing;

use crate::http::client_tls::{ClientProtocol, ClientTls};
mod json;
mod relay;
pub use json::JsonWebhookEndpoint;
pub use relay::{WebhookDirectory, relay_route};

const MAX_ACK: usize = 4096;
/// Maximum serialized callback size, shared with dispatch adapters.
pub const MAX_EVENT: usize = 4 * 1024 * 1024;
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
    /// The event or callback method is invalid or exceeds its budget.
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
    /// The receiver did not return a successful bounded response.
    #[error("webhook response rejected")]
    Response,
}

/// A pinned socket destination with a separately verified TLS identity.
/// Clones share admission capacity. Each attempt uses a fresh client signature.
#[derive(Clone)]
pub struct WebhookEndpoint {
    address: SocketAddr,
    authority: String,
    tls: ClientTls,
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
        // Keep the DER protected on every early return. The selected rustls
        // provider takes ownership exactly once when importing the key.
        let key = SecretBox::new(Box::new(Some(key)));
        if address.port() == 0 || address.ip().is_unspecified() || address.ip().is_multicast() {
            return Err(WebhookErrorReason::Configuration);
        }
        let authority = match &server_name {
            ServerName::DnsName(name) => format!("{}:{}", name.as_ref(), address.port()),
            ServerName::IpAddress(ip) if std::net::IpAddr::from(*ip) == address.ip() => {
                address.to_string()
            }
            _ => return Err(WebhookErrorReason::Configuration),
        };
        let tls = ClientTls::new(
            server_name,
            ClientProtocol::Http1,
            provider,
            roots,
            chain,
            key,
        )
        .map_err(|_| WebhookErrorReason::Configuration)?;
        Ok(Self {
            address,
            authority,
            tls,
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
        self.reserve()?.deliver(method, encoding, payload).await
    }

    fn reserve(&self) -> Result<ReservedAttempt<'_>, WebhookErrorReason> {
        let permit = self
            .capacity
            .try_acquire()
            .map_err(|_| WebhookErrorReason::Busy)?;
        Ok(ReservedAttempt {
            endpoint: self,
            _permit: permit,
        })
    }

    async fn exchange<T, F, Fut>(
        &self,
        request: Request<Full<Bytes>>,
        validate: F,
    ) -> Result<T, WebhookErrorReason>
    where
        F: FnOnce(hyper::Response<hyper::body::Incoming>) -> Fut,
        Fut: Future<Output = Result<T, WebhookErrorReason>>,
    {
        let tcp = TcpStream::connect(self.address)
            .await
            .map_err(|_| WebhookErrorReason::Transport)?;
        let tls = self
            .tls
            .connect(tcp)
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
            validate(response).await
        };
        tokio::pin!(response);
        tokio::select! {
            result = &mut response => result,
            _ = connection => response.await,
        }
    }
}

// Bind one permit to the selected endpoint for the whole exchange. The
// relay can reserve before reading an upload without acquiring twice.
struct ReservedAttempt<'a> {
    endpoint: &'a WebhookEndpoint,
    _permit: SemaphorePermit<'a>,
}

impl ReservedAttempt<'_> {
    async fn deliver(
        self,
        method: &'static str,
        encoding: WebhookEncoding,
        payload: Zeroizing<Vec<u8>>,
    ) -> Result<Bytes, WebhookErrorReason> {
        let request = request(&self.endpoint.authority, method, encoding, payload)?;
        self.submit(request, |response| validate_response(response, encoding))
            .await
    }

    async fn submit<T, F, Fut>(
        self,
        request: Request<Full<Bytes>>,
        validate: F,
    ) -> Result<T, WebhookErrorReason>
    where
        F: FnOnce(hyper::Response<hyper::body::Incoming>) -> Fut,
        Fut: Future<Output = Result<T, WebhookErrorReason>>,
    {
        timeout(ATTEMPT_TIMEOUT, self.endpoint.exchange(request, validate))
            .await
            .map_err(|_| WebhookErrorReason::Timeout)?
    }
}

struct Payload(Zeroizing<Vec<u8>>);

impl AsRef<[u8]> for Payload {
    fn as_ref(&self) -> &[u8] {
        self.0.as_slice()
    }
}

fn validate_method(method: &str) -> Result<(), WebhookErrorReason> {
    let (service, operation) = method
        .strip_prefix('/')
        .and_then(|path| path.split_once('/'))
        .ok_or(WebhookErrorReason::Request)?;
    let identifier = |s: &str| {
        s.as_bytes()
            .first()
            .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    };
    if !service.split('.').all(identifier) || !identifier(operation) {
        return Err(WebhookErrorReason::Request);
    }
    Ok(())
}

fn request(
    authority: &str,
    method: &'static str,
    encoding: WebhookEncoding,
    payload: Zeroizing<Vec<u8>>,
) -> Result<Request<Full<Bytes>>, WebhookErrorReason> {
    validate_method(method)?;
    if payload.len() > MAX_EVENT {
        return Err(WebhookErrorReason::Request);
    }
    let builder = Request::post(method).header("connect-protocol-version", "1");
    post_body(builder, authority, encoding.content_type(), payload)
}

fn post_body(
    builder: axum::http::request::Builder,
    authority: &str,
    media: &'static str,
    payload: Zeroizing<Vec<u8>>,
) -> Result<Request<Full<Bytes>>, WebhookErrorReason> {
    builder
        .header(header::HOST, authority)
        .header(header::CONTENT_TYPE, media)
        .header(header::ACCEPT_ENCODING, "identity")
        .header(header::CONNECTION, "close")
        .body(Full::new(Bytes::from_owner(Payload(payload))))
        .map_err(|_| WebhookErrorReason::Request)
}

async fn validate_response<B: hyper::body::Body<Data = Bytes> + Send + 'static>(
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
    {
        return Err(WebhookErrorReason::Response);
    }
    read_ack(response).await
}

async fn read_ack<B: hyper::body::Body<Data = Bytes> + Send + 'static>(
    response: hyper::Response<B>,
) -> Result<Bytes, WebhookErrorReason>
where
    B::Error: std::error::Error + Send + Sync + 'static,
{
    let headers = response.headers();
    if headers.get_all(header::CONTENT_ENCODING).iter().count() > 1
        || headers
            .get(header::CONTENT_ENCODING)
            .is_some_and(|v| !v.as_bytes().eq_ignore_ascii_case(b"identity"))
    {
        return Err(WebhookErrorReason::Response);
    }
    // Copy out of the HTTP parser's receive buffer into a single wiping owner.
    let ack =
        crate::http::read_data_frames(axum::body::Body::new(response.into_body()), MAX_ACK, None)
            .await
            .map_err(|_| WebhookErrorReason::Response)?;
    Ok(Bytes::from_owner(Payload(ack)))
}

#[cfg(test)]
mod delivery_tests;

#[cfg(test)]
#[path = "webhook_tests.rs"]
mod tests;
