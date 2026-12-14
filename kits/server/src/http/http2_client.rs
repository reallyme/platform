// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Single-authority connection pools for delegated HTTP/2 RPCs.

use std::{
    io,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::Duration,
};

use axum::{
    body::Body,
    http::{Request, Uri, Version, header, uri::Authority},
    response::Response,
};
use futures_util::future::BoxFuture;
use hyper_util::{
    client::legacy::{
        Client,
        connect::{Connected, Connection, HttpConnector},
    },
    rt::{TokioExecutor, TokioIo, TokioTimer},
};
use rustls::{
    RootCertStore,
    crypto::CryptoProvider,
    pki_types::{CertificateDer, PrivateKeyDer, ServerName},
};
use secrecy::SecretBox;
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::TcpStream,
    sync::Semaphore,
    time::{Instant, timeout, timeout_at},
};
use tokio_rustls::client::TlsStream;
use tower::Service;

use super::client_tls::{ClientProtocol, ClientTls};
use crate::config::RequestTimeout;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const POOL_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
// A stalled upstream must not build an open-ended queue across pooled callers.
const MAX_PENDING_REQUESTS: usize = 128;
const MAX_HEADER_BYTES: u32 = 64 * 1024;

/// Bounded failures safe to map at an RPC adapter boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Http2ClientErrorReason {
    /// A valid host and optional nonzero port are required.
    #[error("invalid upstream authority")]
    Authority,
    /// The trust store or client identity cannot be used.
    #[error("invalid upstream credentials")]
    Credentials,
    /// The adapter must supply an origin-relative path without a Host override.
    #[error("invalid upstream request")]
    Request,
    /// The shared pool has no available request slots.
    #[error("upstream at capacity")]
    Busy,
    /// The request expired before response headers arrived.
    #[error("upstream deadline exceeded")]
    Timeout,
    /// The transport failed, including TLS authentication or negotiation.
    #[error("upstream unavailable")]
    Transport,
}

/// A single HTTPS authority and delegated identity. Use a separate instance
/// for each trust boundary. Only clones of that instance share its pool.
#[derive(Clone)]
pub struct MutualTlsHttp2Client {
    authority: Authority,
    client: Client<Connector, Body>,
    pending: Arc<Semaphore>,
}

impl MutualTlsHttp2Client {
    /// Configure an operator-selected upstream. DNS resolution is permitted
    /// for the configured name. No caller-selected destination is accepted.
    ///
    /// # Errors
    /// Returns a typed provisioning error for invalid authorities or credentials.
    pub fn new(
        authority: Authority,
        provider: Arc<CryptoProvider>,
        roots: RootCertStore,
        chain: Vec<CertificateDer<'static>>,
        key: PrivateKeyDer<'static>,
    ) -> Result<Self, Http2ClientErrorReason> {
        let key = SecretBox::new(Box::new(Some(key)));
        let name = server_name(&authority)?;
        let tls = ClientTls::new(name, ClientProtocol::Http2, provider, roots, chain, key)
            .map_err(|_| Http2ClientErrorReason::Credentials)?;
        let mut tcp = HttpConnector::new();
        // This connector handles only the TCP leg. The wrapper below verifies
        // HTTPS and h2 before a connection becomes eligible for pooling.
        tcp.enforce_http(false);
        tcp.set_nodelay(true);
        let connector = Connector {
            authority: authority.clone(),
            tcp,
            tls,
        };
        let client = Client::builder(TokioExecutor::new())
            .http2_only(true)
            .retry_canceled_requests(false)
            .http2_max_header_list_size(MAX_HEADER_BYTES)
            .pool_timer(TokioTimer::new())
            .pool_idle_timeout(POOL_IDLE_TIMEOUT)
            .pool_max_idle_per_host(1)
            .build(connector);
        Ok(Self {
            authority,
            client,
            pending: Arc::new(Semaphore::new(MAX_PENDING_REQUESTS)),
        })
    }

    /// Send one request without redirects or automatic replay. The deadline
    /// covers receipt of headers. Up to 128 requests per pool can wait for
    /// headers concurrently. Keep the response body under listener
    /// admission and stream limits until completion or cancellation.
    ///
    /// # Errors
    /// Rejects authority overrides, overload, transport failures and elapsed deadlines.
    pub async fn request(
        &self,
        mut request: Request<Body>,
        budget: RequestTimeout,
    ) -> Result<Response, Http2ClientErrorReason> {
        let deadline = Instant::now()
            .checked_add(budget.as_duration())
            .ok_or(Http2ClientErrorReason::Request)?;
        let uri = request.uri();
        if uri.scheme().is_some()
            || uri.authority().is_some()
            || !uri.path().starts_with('/')
            || uri.path().starts_with("//")
            || request.headers().contains_key(header::HOST)
        {
            return Err(Http2ClientErrorReason::Request);
        }
        let path = uri
            .path_and_query()
            .cloned()
            .ok_or(Http2ClientErrorReason::Request)?;
        *request.uri_mut() = Uri::builder()
            .scheme("https")
            .authority(self.authority.clone())
            .path_and_query(path)
            .build()
            .map_err(|_| Http2ClientErrorReason::Request)?;
        *request.version_mut() = Version::HTTP_2;
        let _pending = self
            .pending
            .try_acquire()
            .map_err(|_| Http2ClientErrorReason::Busy)?;
        let response = timeout_at(deadline, self.client.request(request))
            .await
            .map_err(|_| Http2ClientErrorReason::Timeout)?
            .map_err(|_| Http2ClientErrorReason::Transport)?;
        Ok(response.map(Body::new))
    }
}

fn server_name(authority: &Authority) -> Result<ServerName<'static>, Http2ClientErrorReason> {
    use Http2ClientErrorReason::Authority as Invalid;
    let host = authority.host();
    if authority.as_str().contains('@')
        || host.is_empty()
        || (authority.as_str() != host && !authority.port_u16().is_some_and(|p| p != 0))
    {
        return Err(Invalid);
    }
    let name = host
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(host);
    ServerName::try_from(name.to_owned()).map_err(|_| Invalid)
}

#[derive(Clone)]
struct Connector {
    authority: Authority,
    tcp: HttpConnector,
    tls: ClientTls,
}

impl Service<Uri> for Connector {
    type Response = TokioIo<AuthenticatedStream>;
    type Error = Http2ClientErrorReason;
    type Future = BoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.tcp
            .poll_ready(cx)
            .map_err(|_| Http2ClientErrorReason::Transport)
    }

    fn call(&mut self, uri: Uri) -> Self::Future {
        if uri.scheme_str() != Some("https") || uri.authority() != Some(&self.authority) {
            return Box::pin(async { Err(Http2ClientErrorReason::Authority) });
        }
        let tcp = self.tcp.call(uri);
        let tls = self.tls.clone();
        Box::pin(async move {
            // One timer covers DNS, TCP and the complete client-authenticated handshake.
            timeout(CONNECT_TIMEOUT, async move {
                let socket = tcp.await.map_err(|_| Http2ClientErrorReason::Transport)?;
                let stream = tls
                    .connect(socket.into_inner())
                    .await
                    .map_err(|_| Http2ClientErrorReason::Transport)?;
                Ok(TokioIo::new(AuthenticatedStream(stream)))
            })
            .await
            .map_err(|_| Http2ClientErrorReason::Timeout)?
        })
    }
}

struct AuthenticatedStream(TlsStream<TcpStream>);

impl Connection for AuthenticatedStream {
    fn connected(&self) -> Connected {
        Connected::new().negotiated_h2()
    }
}

impl AsyncRead for AuthenticatedStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_read(cx, buf)
    }
}

impl AsyncWrite for AuthenticatedStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.0).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.0).poll_shutdown(cx)
    }
}

#[cfg(test)]
#[path = "http2_client_tests.rs"]
mod tests;
