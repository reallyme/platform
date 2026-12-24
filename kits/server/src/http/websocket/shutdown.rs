// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use tokio::time::{Instant, timeout_at};

use super::error::{
    WebSocketCloseReason, WebSocketConfigError, WebSocketShutdownConfigField,
    WebSocketValidationErrorReason,
};

include!("../../generated/native/sdk_http_websocket_shutdown.rs");

impl CloseGracePeriod {
    /// Creates a validated close grace period.
    pub fn new(value: Duration) -> Result<Self, WebSocketConfigError> {
        if value.is_zero() {
            return Err(WebSocketConfigError::InvalidShutdownConfig {
                field: WebSocketShutdownConfigField::CloseGracePeriod,
                reason: WebSocketValidationErrorReason::MustBeGreaterThanZero,
            });
        }

        if value < MINIMUM_CLOSE_GRACE_PERIOD {
            return Err(WebSocketConfigError::InvalidShutdownConfig {
                field: WebSocketShutdownConfigField::CloseGracePeriod,
                reason: WebSocketValidationErrorReason::MustBeAtLeastMinimum,
            });
        }

        if value > MAXIMUM_CLOSE_GRACE_PERIOD {
            return Err(WebSocketConfigError::InvalidShutdownConfig {
                field: WebSocketShutdownConfigField::CloseGracePeriod,
                reason: WebSocketValidationErrorReason::MustBeLessThanOrEqualToMaximum,
            });
        }

        Ok(Self(value))
    }

    /// Returns the grace period as a duration.
    pub const fn as_duration(self) -> Duration {
        self.0
    }

    fn safe_default() -> Self {
        Self(DEFAULT_CLOSE_GRACE_PERIOD)
    }
}

impl WebSocketShutdownConfig {
    /// Constructs validated WebSocket shutdown behavior.
    pub const fn new(close_grace_period: CloseGracePeriod) -> Self {
        Self { close_grace_period }
    }

    /// Returns a conservative safe default shutdown configuration.
    pub fn safe_defaults() -> Self {
        Self {
            close_grace_period: CloseGracePeriod::safe_default(),
        }
    }

    /// Returns the close grace period.
    pub const fn close_grace_period(self) -> CloseGracePeriod {
        self.close_grace_period
    }
}

impl Default for WebSocketShutdownConfig {
    fn default() -> Self {
        Self::safe_defaults()
    }
}

/// Sends a close frame and waits briefly for the peer to finish the close
/// handshake.
///
/// If the peer does not finish the handshake before the grace period expires,
/// the socket is dropped so shutdown does not stall indefinitely.
pub async fn gracefully_close_websocket(
    socket: &mut WebSocket,
    reason: WebSocketCloseReason,
    shutdown: WebSocketShutdownConfig,
) {
    let deadline = Instant::now() + shutdown.close_grace_period().as_duration();
    if !matches!(
        timeout_at(
            deadline,
            socket.send(Message::Close(Some(reason.to_close_frame())))
        )
        .await,
        Ok(Ok(()))
    ) {
        return;
    }
    while let Ok(receive_result) = timeout_at(deadline, socket.recv()).await {
        match receive_result {
            Some(Ok(Message::Close(_))) | None => break,
            Some(Ok(_)) => continue,
            Some(Err(_)) => break,
        }
    }
}

#[cfg(test)]
#[path = "shutdown_tests.rs"]
mod tests;
