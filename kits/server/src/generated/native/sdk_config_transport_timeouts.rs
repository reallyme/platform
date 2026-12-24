// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_transport_timeouts.proto. Do not edit.

/// Typed HTTP transport timeout validation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid HTTP transport timeout: {reason:?}")]
pub struct HttpTransportTimeoutError {
    reason: HttpTransportTimeoutErrorReason,
}

/// Validated deadlines for HTTP connection lifetime and request progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpTransportTimeouts {
    max_connection_age: Duration,
    drain_grace: Duration,
    idle: Duration,
    write_stall: Duration,
}

/// Stable reason for rejecting an HTTP transport deadline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpTransportTimeoutErrorReason {
    /// A zero deadline would disable the corresponding guard.
    ZeroDuration,
    /// The deadline exceeds the operational upper bound.
    AboveMaximum,
}

const _: fn(HttpTransportTimeoutError) -> HttpTransportTimeoutErrorReason =
    HttpTransportTimeoutError::reason;

const _: fn() -> HttpTransportTimeouts = HttpTransportTimeouts::secure_defaults;

type HttpTransportTimeoutsNewSignature =
    fn(
        Duration,
        Duration,
        Duration,
        Duration,
    ) -> Result<HttpTransportTimeouts, HttpTransportTimeoutError>;
const _: HttpTransportTimeoutsNewSignature = HttpTransportTimeouts::new;

const _: fn(HttpTransportTimeouts) -> Duration = HttpTransportTimeouts::max_connection_age;

const _: fn(HttpTransportTimeouts) -> Duration = HttpTransportTimeouts::drain_grace;

const _: fn(HttpTransportTimeouts) -> Duration = HttpTransportTimeouts::idle;

const _: fn(HttpTransportTimeouts) -> Duration = HttpTransportTimeouts::write_stall;
