// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_mutual_tls.proto. Do not edit.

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

const _: fn(&rustls::ServerConnection) -> Option<VerifiedClientCertificate> =
    VerifiedClientCertificate::from_connection;

const _: fn(&VerifiedClientCertificate) -> &CertificateDer<'static> =
    VerifiedClientCertificate::leaf;

type ListenerMutualTlsNewSignature = fn(
    Arc<CryptoProvider>,
    RootCertStore,
    Vec<CertificateDer<'static>>,
    PrivateKeyDer<'static>,
) -> Result<ListenerMutualTls, ListenerTlsErrorReason>;
const _: ListenerMutualTlsNewSignature = ListenerMutualTls::new;

#[cfg(feature = "http3")]
const _: fn(
    Arc<CryptoProvider>,
    Vec<CertificateDer<'static>>,
    PrivateKeyDer<'static>,
) -> Result<ListenerServerTls, ListenerTlsErrorReason> = ListenerServerTls::new;
