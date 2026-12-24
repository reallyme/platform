// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use super::error::{
    WebSocketConfigError, WebSocketHeartbeatConfigField, WebSocketValidationErrorReason,
};

include!("../../generated/native/sdk_http_websocket_heartbeat.rs");

impl HeartbeatInterval {
    /// Creates a validated heartbeat interval.
    pub fn new(value: Duration) -> Result<Self, WebSocketConfigError> {
        if value.is_zero() {
            return Err(WebSocketConfigError::InvalidHeartbeatConfig {
                field: WebSocketHeartbeatConfigField::HeartbeatInterval,
                reason: WebSocketValidationErrorReason::MustBeGreaterThanZero,
            });
        }

        if value < MINIMUM_HEARTBEAT_INTERVAL {
            return Err(WebSocketConfigError::InvalidHeartbeatConfig {
                field: WebSocketHeartbeatConfigField::HeartbeatInterval,
                reason: WebSocketValidationErrorReason::MustBeAtLeastMinimum,
            });
        }

        if value > MAXIMUM_HEARTBEAT_INTERVAL {
            return Err(WebSocketConfigError::InvalidHeartbeatConfig {
                field: WebSocketHeartbeatConfigField::HeartbeatInterval,
                reason: WebSocketValidationErrorReason::MustBeLessThanOrEqualToMaximum,
            });
        }

        Ok(Self(value))
    }

    /// Returns the interval as a duration.
    pub const fn as_duration(self) -> Duration {
        self.0
    }

    fn safe_default() -> Self {
        Self(DEFAULT_HEARTBEAT_INTERVAL)
    }
}

impl IdleTimeout {
    /// Creates a validated idle timeout.
    pub fn new(value: Duration) -> Result<Self, WebSocketConfigError> {
        if value.is_zero() {
            return Err(WebSocketConfigError::InvalidHeartbeatConfig {
                field: WebSocketHeartbeatConfigField::IdleTimeout,
                reason: WebSocketValidationErrorReason::MustBeGreaterThanZero,
            });
        }

        if value < MINIMUM_IDLE_TIMEOUT {
            return Err(WebSocketConfigError::InvalidHeartbeatConfig {
                field: WebSocketHeartbeatConfigField::IdleTimeout,
                reason: WebSocketValidationErrorReason::MustBeAtLeastMinimum,
            });
        }

        if value > MAXIMUM_IDLE_TIMEOUT {
            return Err(WebSocketConfigError::InvalidHeartbeatConfig {
                field: WebSocketHeartbeatConfigField::IdleTimeout,
                reason: WebSocketValidationErrorReason::MustBeLessThanOrEqualToMaximum,
            });
        }

        Ok(Self(value))
    }

    /// Returns the timeout as a duration.
    pub const fn as_duration(self) -> Duration {
        self.0
    }

    fn safe_default() -> Self {
        Self(DEFAULT_IDLE_TIMEOUT)
    }
}

impl WebSocketHeartbeatConfig {
    /// Constructs validated heartbeat configuration.
    pub fn new(
        heartbeat_interval: HeartbeatInterval,
        idle_timeout: IdleTimeout,
    ) -> Result<Self, WebSocketConfigError> {
        if idle_timeout.as_duration() <= heartbeat_interval.as_duration() {
            return Err(WebSocketConfigError::InvalidHeartbeatConfig {
                field: WebSocketHeartbeatConfigField::IdleTimeout,
                reason: WebSocketValidationErrorReason::IdleTimeoutMustExceedHeartbeatInterval,
            });
        }

        Ok(Self {
            heartbeat_interval,
            idle_timeout,
        })
    }

    /// Returns a conservative safe default heartbeat configuration.
    pub fn safe_defaults() -> Self {
        Self {
            heartbeat_interval: HeartbeatInterval::safe_default(),
            idle_timeout: IdleTimeout::safe_default(),
        }
    }

    /// Returns the heartbeat interval.
    pub const fn heartbeat_interval(self) -> HeartbeatInterval {
        self.heartbeat_interval
    }

    /// Returns the idle timeout.
    pub const fn idle_timeout(self) -> IdleTimeout {
        self.idle_timeout
    }
}

impl Default for WebSocketHeartbeatConfig {
    fn default() -> Self {
        Self::safe_defaults()
    }
}

#[cfg(test)]
#[path = "heartbeat_tests.rs"]
mod tests;
