// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Require a client CertificateVerify on this particular connection.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use rustls::{
    ClientConfig, RootCertStore, SignatureAlgorithm, SignatureScheme,
    client::{ResolvesClientCert, Resumption},
    crypto::CryptoProvider,
    pki_types::{CertificateDer, PrivateKeyDer, ServerName},
    sign::{CertifiedKey, Signer, SigningKey, SingleCertAndKey},
};
use tokio::net::TcpStream;
use tokio_rustls::{TlsConnector, client::TlsStream};

use secrecy::{ExposeSecretMut, SecretBox};

#[derive(Debug, Clone, Copy, thiserror::Error)]
pub(crate) enum ClientTlsErrorReason {
    #[error("invalid outbound identity or trust")]
    Configuration,
    #[error("client-authenticated handshake failed")]
    Handshake,
    #[error("unexpected negotiated protocol")]
    Protocol,
}

#[derive(Clone, Copy)]
pub(crate) enum ClientProtocol {
    #[cfg(feature = "webhook")]
    Http1,
    #[cfg(feature = "mtls-http2-client")]
    Http2,
}

impl ClientProtocol {
    fn alpn(self) -> &'static [u8] {
        match self {
            #[cfg(feature = "webhook")]
            Self::Http1 => b"http/1.1",
            #[cfg(feature = "mtls-http2-client")]
            Self::Http2 => b"h2",
        }
    }

    fn accepts(self, negotiated: Option<&[u8]>) -> bool {
        match self {
            #[cfg(feature = "webhook")]
            Self::Http1 => negotiated.is_none() || negotiated == Some(self.alpn()),
            #[cfg(feature = "mtls-http2-client")]
            Self::Http2 => negotiated == Some(self.alpn()),
        }
    }
}

#[derive(Clone)]
pub(crate) struct ClientTls {
    template: Arc<ClientConfig>,
    identity: Arc<CertifiedKey>,
    name: ServerName<'static>,
    protocol: ClientProtocol,
}

impl ClientTls {
    pub(crate) fn new(
        name: ServerName<'static>,
        protocol: ClientProtocol,
        provider: Arc<CryptoProvider>,
        roots: RootCertStore,
        chain: Vec<CertificateDer<'static>>,
        mut key: SecretBox<Option<PrivateKeyDer<'static>>>,
    ) -> Result<Self, ClientTlsErrorReason> {
        use ClientTlsErrorReason::Configuration;
        if roots.is_empty() || chain.is_empty() {
            return Err(Configuration);
        }
        let key = key.expose_secret_mut().take().ok_or(Configuration)?;
        let identity = CertifiedKey::from_der(chain, key, &provider).map_err(|_| Configuration)?;
        identity.keys_match().map_err(|_| Configuration)?;
        let mut template = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|_| Configuration)?
            .with_root_certificates(roots)
            .with_no_client_auth();
        template.resumption = Resumption::disabled();
        template.alpn_protocols = vec![protocol.alpn().to_vec()];
        Ok(Self {
            template: Arc::new(template),
            identity: Arc::new(identity),
            name,
            protocol,
        })
    }

    pub(crate) async fn connect(
        &self,
        tcp: TcpStream,
    ) -> Result<TlsStream<TcpStream>, ClientTlsErrorReason> {
        // A shared flag would allow a simultaneous handshake on another socket
        // to authorize this one. Resumption also skips certificate exchange.
        let signed = Arc::new(AtomicBool::new(false));
        let mut config = self.template.as_ref().clone();
        let mut certificate = self.identity.as_ref().clone();
        certificate.key = Arc::new(AttemptKey {
            key: Arc::clone(&self.identity.key),
            signed: Arc::clone(&signed),
        });
        let resolver: Arc<dyn ResolvesClientCert> = Arc::new(SingleCertAndKey::from(certificate));
        config.client_auth_cert_resolver = resolver;
        let tls = TlsConnector::from(Arc::new(config))
            .connect(self.name.clone(), tcp)
            .await
            .map_err(|_| ClientTlsErrorReason::Handshake)?;
        if !signed.load(Ordering::Acquire) {
            return Err(ClientTlsErrorReason::Handshake);
        }
        if !self.protocol.accepts(tls.get_ref().1.alpn_protocol()) {
            return Err(ClientTlsErrorReason::Protocol);
        }
        Ok(tls)
    }
}

struct AttemptKey {
    key: Arc<dyn SigningKey>,
    signed: Arc<AtomicBool>,
}

impl std::fmt::Debug for AttemptKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AttemptKey([redacted])")
    }
}

impl SigningKey for AttemptKey {
    fn choose_scheme(&self, offered: &[SignatureScheme]) -> Option<Box<dyn Signer>> {
        Some(Box::new(AttemptSigner {
            inner: self.key.choose_scheme(offered)?,
            signed: Arc::clone(&self.signed),
        }))
    }

    fn algorithm(&self) -> SignatureAlgorithm {
        self.key.algorithm()
    }
}

struct AttemptSigner {
    inner: Box<dyn Signer>,
    signed: Arc<AtomicBool>,
}

impl std::fmt::Debug for AttemptSigner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AttemptSigner([redacted])")
    }
}

impl Signer for AttemptSigner {
    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, rustls::Error> {
        let signature = self.inner.sign(message)?;
        self.signed.store(true, Ordering::Release);
        Ok(signature)
    }

    fn scheme(&self) -> SignatureScheme {
        self.inner.scheme()
    }
}
