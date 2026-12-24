// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_websocket_heartbeat.proto. Do not edit.

/// Validated ping heartbeat interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeartbeatInterval(Duration);

/// Validated idle timeout for a WebSocket connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdleTimeout(Duration);

/// Validated heartbeat and idle-timeout configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebSocketHeartbeatConfig {
    heartbeat_interval: HeartbeatInterval,
    idle_timeout: IdleTimeout,
}

const _: fn(Duration) -> Result<HeartbeatInterval, WebSocketConfigError> = HeartbeatInterval::new;

const _: fn(HeartbeatInterval) -> Duration = HeartbeatInterval::as_duration;

const _: fn(Duration) -> Result<IdleTimeout, WebSocketConfigError> = IdleTimeout::new;

const _: fn(IdleTimeout) -> Duration = IdleTimeout::as_duration;

const _: fn(
    HeartbeatInterval,
    IdleTimeout,
) -> Result<WebSocketHeartbeatConfig, WebSocketConfigError> = WebSocketHeartbeatConfig::new;

const _: fn() -> WebSocketHeartbeatConfig = WebSocketHeartbeatConfig::safe_defaults;

const _: fn(WebSocketHeartbeatConfig) -> HeartbeatInterval =
    WebSocketHeartbeatConfig::heartbeat_interval;

const _: fn(WebSocketHeartbeatConfig) -> IdleTimeout = WebSocketHeartbeatConfig::idle_timeout;

/// Conservative default server heartbeat interval.
pub const DEFAULT_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(30);

/// Conservative default idle timeout.
pub const DEFAULT_IDLE_TIMEOUT: Duration = Duration::from_secs(90);

/// Minimum heartbeat interval allowed by the platform.
///
/// Very small intervals can create avoidable timer churn and network noise
/// across many concurrent WebSocket connections.
pub const MINIMUM_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(1);

/// Maximum heartbeat interval allowed by the platform.
///
/// This ceiling keeps dead peer detection from being accidentally configured
/// so high that idle connections linger for operationally surprising periods.
pub const MAXIMUM_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(300);

/// Minimum idle timeout allowed by the platform.
///
/// Idle timeout must leave enough time for at least one heartbeat cycle and
/// avoid immediate disconnect churn under ordinary scheduling jitter.
pub const MINIMUM_IDLE_TIMEOUT: Duration = Duration::from_secs(5);

/// Maximum idle timeout allowed by the platform.
///
/// This bounds how long inactive connections can consume runtime resources
/// before the infrastructure layer closes them.
pub const MAXIMUM_IDLE_TIMEOUT: Duration = Duration::from_secs(900);
