// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_websocket_metrics.proto. Do not edit.

/// Low-cardinality connection close outcome label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebSocketConnectionOutcomeLabel {
    /// The peer closed the socket.
    PeerClosed,
    /// The server closed the socket intentionally.
    ServerClosed,
    /// The handler failed internally.
    HandlerError,
    /// The transport failed unexpectedly.
    TransportError,
}

/// Low-cardinality connection error label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebSocketConnectionErrorLabel {
    /// The user handler failed.
    HandlerError,
    /// The underlying socket transport failed.
    TransportError,
}

const _: fn(WebSocketConnectionOutcomeLabel) -> &'static str =
    WebSocketConnectionOutcomeLabel::as_str;

const _: fn(WebSocketConnectionErrorLabel) -> &'static str = WebSocketConnectionErrorLabel::as_str;

const _: fn() = self::describe_websocket_metrics;

const _: fn() = self::record_websocket_connection_opened;

const _: fn(WebSocketConnectionOutcome) = self::record_websocket_connection_closed;

const _: fn(WebSocketConnectionErrorLabel) = self::record_websocket_connection_error;

const _: fn() = self::record_websocket_connection_timeout;
