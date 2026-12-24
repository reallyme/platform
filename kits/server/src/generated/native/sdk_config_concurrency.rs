// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_concurrency.proto. Do not edit.

/// Typed validation error for connection admission limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid connection limit: {reason:?}")]
pub struct ConnectionLimitError {
    reason: ConnectionLimitErrorReason,
}

/// Validated in-flight request concurrency limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeConcurrencyLimit(usize);

/// Classified connection admission limit validation failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionLimitErrorReason {
    /// The global connection bound must be positive.
    ZeroGlobal,
    /// The per-source connection bound must be positive.
    ZeroPerSource,
    /// A configured bound exceeds the platform maximum.
    AboveMaximum,
    /// Per-source capacity cannot exceed the listener-wide capacity.
    PerSourceExceedsGlobal,
}

/// Runtime resource-limit enforcement model.
///
/// Pingora uses approximate estimators for some high-scale observations. For
/// ReallyMe admission control we intentionally use exact, fail-closed limits:
/// a request or connection is either admitted by a bounded limiter or rejected
/// through a stable public overload response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceLimitEnforcement {
    /// Exact in-process fail-closed enforcement.
    ExactFailClosed,
}

const _: fn(ConnectionLimitError) -> ConnectionLimitErrorReason = ConnectionLimitError::reason;

const _: fn() -> ConnectionLimitConfig = ConnectionLimitConfig::secure_defaults;

const _: fn(usize, usize) -> Result<ConnectionLimitConfig, ConnectionLimitError> =
    ConnectionLimitConfig::new;

const _: fn(ConnectionLimitConfig) -> usize = ConnectionLimitConfig::max_live;

const _: fn(ConnectionLimitConfig) -> usize = ConnectionLimitConfig::max_per_source;

const _: fn(usize, ConcurrencyLimitConfigField) -> Result<RuntimeConcurrencyLimit, ConfigError> =
    RuntimeConcurrencyLimit::new;

const _: fn(RuntimeConcurrencyLimit) -> usize = RuntimeConcurrencyLimit::as_usize;

const _: fn(RuntimeConcurrencyLimit) -> ResourceLimitEnforcement =
    RuntimeConcurrencyLimit::enforcement;

/// Default maximum number of concurrent HTTP requests handled by one server process.
///
/// This is intentionally conservative. It prevents accidental unbounded request
/// fan-in while leaving enough headroom for ordinary API workloads. Server
/// compositions can raise or lower it explicitly after load testing.
pub const DEFAULT_HTTP_IN_FLIGHT_REQUEST_LIMIT_VALUE: usize = 4096;

/// Default maximum number of concurrent gRPC requests handled by one server process.
pub const DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT_VALUE: usize = 4096;

/// Default maximum number of active WebSocket connections per runtime config.
///
/// WebSocket connections are long-lived and can hold memory for bounded
/// queues, heartbeat state, and app handlers. The default therefore starts
/// lower than HTTP/gRPC request concurrency and should be tuned per server
/// composition after load testing.
pub const DEFAULT_WEBSOCKET_CONNECTION_LIMIT_VALUE: usize = 1024;

/// Platform maximum for runtime in-flight request limits.
///
/// A single process accepting more concurrent application requests than this
/// usually indicates missing admission control or a need for horizontal scale.
pub const MAX_IN_FLIGHT_REQUEST_LIMIT_VALUE: usize = 65536;

/// Default HTTP in-flight request limit.
pub const DEFAULT_HTTP_IN_FLIGHT_REQUEST_LIMIT: RuntimeConcurrencyLimit = {
    assert!(
        DEFAULT_HTTP_IN_FLIGHT_REQUEST_LIMIT_VALUE > 0
            && DEFAULT_HTTP_IN_FLIGHT_REQUEST_LIMIT_VALUE <= MAX_IN_FLIGHT_REQUEST_LIMIT_VALUE
    );
    RuntimeConcurrencyLimit::new_unchecked(DEFAULT_HTTP_IN_FLIGHT_REQUEST_LIMIT_VALUE)
};

/// Default gRPC in-flight request limit.
pub const DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT: RuntimeConcurrencyLimit = {
    assert!(
        DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT_VALUE > 0
            && DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT_VALUE <= MAX_IN_FLIGHT_REQUEST_LIMIT_VALUE
    );
    RuntimeConcurrencyLimit::new_unchecked(DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT_VALUE)
};

/// Default WebSocket active-connection limit.
pub const DEFAULT_WEBSOCKET_CONNECTION_LIMIT: RuntimeConcurrencyLimit = {
    assert!(
        DEFAULT_WEBSOCKET_CONNECTION_LIMIT_VALUE > 0
            && DEFAULT_WEBSOCKET_CONNECTION_LIMIT_VALUE <= MAX_IN_FLIGHT_REQUEST_LIMIT_VALUE
    );
    RuntimeConcurrencyLimit::new_unchecked(DEFAULT_WEBSOCKET_CONNECTION_LIMIT_VALUE)
};

/// Maximum accepted runtime concurrency limit.
pub const MAX_IN_FLIGHT_REQUEST_LIMIT: RuntimeConcurrencyLimit = {
    assert!(MAX_IN_FLIGHT_REQUEST_LIMIT_VALUE > 0);
    RuntimeConcurrencyLimit::new_unchecked(MAX_IN_FLIGHT_REQUEST_LIMIT_VALUE)
};
