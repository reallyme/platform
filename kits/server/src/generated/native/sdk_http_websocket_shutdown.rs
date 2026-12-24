// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_websocket_shutdown.proto. Do not edit.

/// Validated grace period for a WebSocket close handshake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloseGracePeriod(Duration);

/// Validated shutdown behavior for WebSocket connections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebSocketShutdownConfig {
    close_grace_period: CloseGracePeriod,
}

const _: fn(Duration) -> Result<CloseGracePeriod, WebSocketConfigError> = CloseGracePeriod::new;

const _: fn(CloseGracePeriod) -> Duration = CloseGracePeriod::as_duration;

const _: fn(CloseGracePeriod) -> WebSocketShutdownConfig = WebSocketShutdownConfig::new;

const _: fn() -> WebSocketShutdownConfig = WebSocketShutdownConfig::safe_defaults;

const _: fn(WebSocketShutdownConfig) -> CloseGracePeriod =
    WebSocketShutdownConfig::close_grace_period;

/// Conservative default grace period for close handshakes.
pub const DEFAULT_CLOSE_GRACE_PERIOD: Duration = Duration::from_secs(5);

/// Minimum close grace period allowed by the platform.
///
/// Extremely short close periods make graceful shutdown behave like an abort
/// under normal scheduler jitter.
pub const MINIMUM_CLOSE_GRACE_PERIOD: Duration = Duration::from_secs(1);

/// Maximum close grace period allowed by the platform.
///
/// This bounds how long shutdown can wait on a non-cooperative peer before the
/// socket is dropped.
pub const MAXIMUM_CLOSE_GRACE_PERIOD: Duration = Duration::from_secs(30);
