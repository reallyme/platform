// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use axum::extract::ws::CloseFrame;
use thiserror::Error;

include!("../../generated/native/sdk_http_websocket_error.rs");

impl WebSocketCloseReason {
    /// Returns the WebSocket close code associated with this reason.
    pub const fn code(self) -> u16 {
        match self {
            Self::NormalClosure => 1000,
            Self::GoingAway | Self::ServerShutdown | Self::IdleTimeout => 1001,
            Self::InvalidMessage | Self::PolicyViolation => 1008,
            Self::ProtocolError => 1002,
            Self::InvalidPayload => 1007,
            Self::MessageTooLarge => 1009,
            Self::InternalError => 1011,
        }
    }

    /// Returns the stable public close reason text.
    pub const fn reason_text(self) -> &'static str {
        match self {
            Self::NormalClosure => "normal closure",
            Self::GoingAway => "going away",
            Self::ServerShutdown => "server shutdown",
            Self::IdleTimeout => "idle timeout",
            Self::MessageTooLarge => "message too large",
            Self::InvalidMessage => "invalid message",
            Self::ProtocolError => "protocol error",
            Self::InvalidPayload => "invalid payload",
            Self::PolicyViolation => "policy violation",
            Self::InternalError => "internal error",
        }
    }

    /// Returns a stable Axum close frame for this reason.
    pub fn to_close_frame(self) -> CloseFrame {
        CloseFrame {
            code: self.code(),
            reason: self.reason_text().into(),
        }
    }
}

impl WebSocketConnectionLimitError {
    /// Creates a typed WebSocket connection-limit failure.
    pub const fn new(reason: WebSocketConnectionLimitErrorReason) -> Self {
        Self { reason }
    }

    /// Returns the reason the connection was rejected.
    pub const fn reason(self) -> WebSocketConnectionLimitErrorReason {
        self.reason
    }
}

impl WebSocketSendError {
    /// Creates a typed outbound-send failure.
    pub const fn new(reason: WebSocketSendErrorReason) -> Self {
        Self { reason }
    }

    /// Returns the reason for the outbound-send failure.
    pub const fn reason(self) -> WebSocketSendErrorReason {
        self.reason
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
