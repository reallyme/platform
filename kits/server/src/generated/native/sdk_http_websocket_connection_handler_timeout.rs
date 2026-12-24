// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_websocket_connection_handler_timeout.proto. Do not edit.

/// Validation error for a WebSocket handler execution deadline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid websocket handler timeout: {reason:?}")]
pub struct WebSocketHandlerTimeoutError {
    reason: WebSocketHandlerTimeoutErrorReason,
}

/// Typed reason a WebSocket handler execution deadline is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebSocketHandlerTimeoutErrorReason {
    /// A zero duration cannot bound handler execution.
    Zero,
    /// A long handler deadline defeats the connection lifetime bound.
    ExceedsMaximum,
}

const _: fn(WebSocketHandlerTimeoutError) -> WebSocketHandlerTimeoutErrorReason =
    WebSocketHandlerTimeoutError::reason;

const _: fn(
    WebSocketConnectionRuntime,
    Duration,
) -> Result<WebSocketConnectionRuntime, WebSocketHandlerTimeoutError> =
    WebSocketConnectionRuntime::with_handler_timeout;

const _: fn(&WebSocketConnectionRuntime) -> Duration = WebSocketConnectionRuntime::handler_timeout;
