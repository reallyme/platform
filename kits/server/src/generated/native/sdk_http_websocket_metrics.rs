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

impl WebSocketConnectionOutcomeLabel {
    /// Returns the stable label value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PeerClosed => "peer_closed",
            Self::ServerClosed => "server_closed",
            Self::HandlerError => "handler_error",
            Self::TransportError => "transport_error",
        }
    }
}

impl WebSocketConnectionErrorLabel {
    /// Returns the stable label value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HandlerError => "handler_error",
            Self::TransportError => "transport_error",
        }
    }
}

const _: fn() = self::describe_websocket_metrics;

const _: fn() = self::record_websocket_connection_opened;

const _: fn(WebSocketConnectionOutcome) = self::record_websocket_connection_closed;

const _: fn(WebSocketConnectionErrorLabel) = self::record_websocket_connection_error;

const _: fn() = self::record_websocket_connection_timeout;
