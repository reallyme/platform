// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_webhook.proto. Do not edit.

/// Serialization selected by the provisioned receiver.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum WebhookEncoding {
    /// Protobuf binary.
    Protobuf,
    /// Standard protobuf JSON.
    Json,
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

const _: fn(WebhookEncoding) -> &'static str = WebhookEncoding::content_type;

type WebhookEndpointNewSignature = fn(
    SocketAddr,
    ServerName<'static>,
    Arc<rustls::crypto::CryptoProvider>,
    RootCertStore,
    Vec<CertificateDer<'static>>,
    PrivateKeyDer<'static>,
) -> Result<WebhookEndpoint, WebhookErrorReason>;
const _: WebhookEndpointNewSignature = WebhookEndpoint::new;

/// Maximum serialized callback size, shared with dispatch adapters.
pub const MAX_EVENT: usize = 4194304;
