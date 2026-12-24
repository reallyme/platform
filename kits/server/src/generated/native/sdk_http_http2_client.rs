// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_http2_client.proto. Do not edit.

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

type MutualTlsHttp2ClientNewSignature = fn(
    Authority,
    Arc<CryptoProvider>,
    RootCertStore,
    Vec<CertificateDer<'static>>,
    PrivateKeyDer<'static>,
) -> Result<MutualTlsHttp2Client, Http2ClientErrorReason>;
const _: MutualTlsHttp2ClientNewSignature = MutualTlsHttp2Client::new;
