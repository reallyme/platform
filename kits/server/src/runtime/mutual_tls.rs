// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! TLS ingress for hosts terminating TLS in Server Kit.

use rustls::{
    RootCertStore, ServerConfig,
    crypto::CryptoProvider,
    pki_types::{CertificateDer, PrivateKeyDer},
    server::{NoServerSessionStorage, WebPkiClientVerifier},
};
use secrecy::{ExposeSecretMut, SecretBox};
use std::{
    io,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::Duration,
};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio_rustls::{TlsAcceptor, server::TlsStream};

use super::connection_guard::BoundedTcpStream;
use crate::task::ShutdownToken;

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

/// Verified leaf from the current TLS connection. Hosts must still check
/// authorization and revocation for each operation.
#[derive(Clone)]
pub struct VerifiedClientCertificate(Arc<CertificateDer<'static>>);

impl VerifiedClientCertificate {
    /// Capture a client identity from a host-owned rustls listener after
    /// handshake verification. Use a verifier that authenticates the client
    /// chain against the host's configured trust store.
    pub fn from_connection(connection: &rustls::ServerConnection) -> Option<Self> {
        if connection.is_handshaking() {
            return None;
        }
        let leaf = connection.peer_certificates()?.first()?.clone();
        Some(Self(Arc::new(leaf)))
    }

    // Both app-facing extensions describe the same completed handshake.
    // Keep them together for HTTP routes and tonic interceptors.
    pub(crate) fn attach(self, extensions: &mut axum::http::Extensions) {
        extensions.insert(crate::http::VerifiedTransportSecurity::mutual_tls_verified());
        extensions.insert(self);
    }

    #[cfg(feature = "http3")]
    pub(super) fn from_quic(connection: &quinn::Connection) -> Option<Self> {
        let chain = connection
            .peer_identity()?
            .downcast::<Vec<CertificateDer<'static>>>()
            .ok()?;
        Some(Self(Arc::new(chain.first()?.clone())))
    }

    /// Borrow the DER identity for an application-owned registration lookup.
    pub fn leaf(&self) -> &CertificateDer<'static> {
        &self.0
    }
}

/// Mutual TLS settings restricted to an explicit client trust store.
#[derive(Clone)]
pub struct ListenerMutualTls(ListenerTls);

/// Server-authenticated HTTPS for clients without a client certificate.
/// This identity cannot be passed to listeners requiring mutual TLS.
#[cfg(feature = "http3")]
#[derive(Clone)]
pub struct ListenerServerTls(pub(super) ListenerTls);

#[derive(Clone)]
pub(super) struct ListenerTls {
    pub(super) require_client: bool,
    pub(super) config: Arc<ServerConfig>,
    require_h2: bool,
}

/// Safe configuration failures before opening a listener.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ListenerTlsErrorReason {
    /// A nonempty client trust store is required.
    #[error("invalid listener client trust")]
    ClientTrust,
    /// The TLS provider or supplied server identity cannot be used.
    #[error("invalid listener identity")]
    ServerIdentity,
}

impl ListenerMutualTls {
    /// Require a trusted client certificate on each connection. A fresh
    /// handshake avoids inheriting an identity from cached session state.
    pub fn new(
        provider: Arc<CryptoProvider>,
        client_roots: RootCertStore,
        chain: Vec<CertificateDer<'static>>,
        key: PrivateKeyDer<'static>,
    ) -> Result<Self, ListenerTlsErrorReason> {
        let mut key = SecretBox::new(Box::new(Some(key)));
        let verifier = WebPkiClientVerifier::builder_with_provider(
            Arc::new(client_roots),
            Arc::clone(&provider),
        )
        .build()
        .map_err(|_| ListenerTlsErrorReason::ClientTrust)?;
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|_| ListenerTlsErrorReason::ServerIdentity)?
            .with_client_cert_verifier(verifier)
            .with_single_cert(
                chain,
                key.expose_secret_mut()
                    .take()
                    .ok_or(ListenerTlsErrorReason::ServerIdentity)?,
            )
            .map_err(|_| ListenerTlsErrorReason::ServerIdentity)?;
        Ok(Self(ListenerTls::new(config, true)))
    }

    #[cfg(feature = "tonic-grpc")]
    pub(super) fn h2_only(mut self) -> Self {
        self.0.require_h2 = true;
        Arc::make_mut(&mut self.0.config).alpn_protocols = vec![b"h2".to_vec()];
        self
    }
}

#[cfg(feature = "http3")]
impl ListenerServerTls {
    /// Use the same identity for QUIC and HTTPS over TCP.
    pub fn new(
        provider: Arc<CryptoProvider>,
        chain: Vec<CertificateDer<'static>>,
        key: PrivateKeyDer<'static>,
    ) -> Result<Self, ListenerTlsErrorReason> {
        let mut key = SecretBox::new(Box::new(Some(key)));
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|_| ListenerTlsErrorReason::ServerIdentity)?
            .with_no_client_auth()
            .with_single_cert(
                chain,
                key.expose_secret_mut()
                    .take()
                    .ok_or(ListenerTlsErrorReason::ServerIdentity)?,
            )
            .map_err(|_| ListenerTlsErrorReason::ServerIdentity)?;
        Ok(Self(ListenerTls::new(config, false)))
    }
}

#[derive(Clone)]
pub(crate) struct DirectTls;

impl From<ListenerMutualTls> for ListenerTls {
    fn from(tls: ListenerMutualTls) -> Self {
        tls.0
    }
}

impl ListenerTls {
    fn new(mut config: ServerConfig, require_client: bool) -> Self {
        config.max_early_data_size = 0;
        config.session_storage = Arc::new(NoServerSessionStorage {});
        config.send_tls13_tickets = 0;
        config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
        Self {
            config: Arc::new(config),
            require_h2: false,
            require_client,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum TlsHttpProtocol {
    Http1,
    Http2,
}

impl TlsHttpProtocol {
    pub(super) fn accepts(self, version: axum::http::Version) -> bool {
        use axum::http::Version;
        match self {
            Self::Http1 => matches!(version, Version::HTTP_10 | Version::HTTP_11),
            Self::Http2 => version == Version::HTTP_2,
        }
    }
}

pub(super) enum ListenerIo {
    Plain(BoundedTcpStream),
    Tls(
        Box<TlsStream<BoundedTcpStream>>,
        Option<VerifiedClientCertificate>,
    ),
}

impl ListenerIo {
    pub(super) async fn accept(
        stream: BoundedTcpStream,
        tls: Option<impl Into<ListenerTls>>,
        mut shutdown: ShutdownToken,
    ) -> Option<Self> {
        let Some(tls) = tls else {
            return Some(Self::Plain(stream));
        };
        let tls = tls.into();
        let handshake = TlsAcceptor::from(tls.config).accept(stream);
        let socket = tokio::select! {
            biased;
            _ = shutdown.cancelled() => return None,
            result = tokio::time::timeout(HANDSHAKE_TIMEOUT, handshake) => result.ok()?.ok()?,
        };
        let session = socket.get_ref().1;
        if tls.require_h2 && session.alpn_protocol() != Some(b"h2") {
            return None;
        }
        let identity = if tls.require_client {
            Some(VerifiedClientCertificate::from_connection(session)?)
        } else {
            None
        };
        Some(Self::Tls(Box::new(socket), identity))
    }

    pub(super) fn tls_protocol(&self) -> Option<TlsHttpProtocol> {
        match self {
            Self::Plain(_) => None,
            Self::Tls(tls, _) => Some(match tls.get_ref().1.alpn_protocol() {
                Some(b"h2") => TlsHttpProtocol::Http2,
                // Legacy TLS clients can omit ALPN. HTTP/2 requires it.
                _ => TlsHttpProtocol::Http1,
            }),
        }
    }

    pub(super) fn peer(&self) -> Option<VerifiedClientCertificate> {
        match self {
            Self::Plain(_) => None,
            Self::Tls(_, peer) => peer.clone(),
        }
    }

    fn io(&mut self) -> Pin<&mut (dyn Socket + Unpin)> {
        match self {
            Self::Plain(tcp) => Pin::new(tcp),
            Self::Tls(tls, _) => Pin::new(tls.as_mut()),
        }
    }
}

trait Socket: AsyncRead + AsyncWrite {}
impl<T: AsyncRead + AsyncWrite> Socket for T {}

impl AsyncRead for ListenerIo {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        self.io().poll_read(cx, buf)
    }
}

impl AsyncWrite for ListenerIo {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.io().poll_write(cx, buf)
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.io().poll_flush(cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.io().poll_shutdown(cx)
    }
}

#[cfg(feature = "tonic-grpc")]
impl tonic::transport::server::Connected for ListenerIo {
    type ConnectInfo = super::connection_guard::BoundedTcpConnectInfo;
    fn connect_info(&self) -> Self::ConnectInfo {
        let mut info = match self {
            Self::Plain(tcp) => tcp.connect_info(),
            Self::Tls(tls, _) => tls.get_ref().0.connect_info(),
        };
        info.client = self.peer();
        info
    }
}

#[cfg(test)]
#[path = "mutual_tls_tests.rs"]
mod tests;
