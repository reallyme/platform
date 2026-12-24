// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use super::error::{
    ConfigError, ConfigValidationErrorReason, ObservabilityConfigField, TimeoutConfigField,
};

include!("../generated/native/sdk_config_timing.rs");

impl RequestTimeout {
    /// Constructs a validated request timeout.
    pub fn new(value: Duration) -> Result<Self, ConfigError> {
        if value.is_zero() {
            return Err(ConfigError::InvalidTimeoutConfig {
                field: TimeoutConfigField::RequestTimeout,
                reason: ConfigValidationErrorReason::MustBeGreaterThanZero,
            });
        }

        Ok(Self(value))
    }

    /// Returns the timeout as a `Duration`.
    pub fn as_duration(self) -> Duration {
        self.0
    }
}

impl MetricsIdleTimeout {
    /// Constructs a validated metrics idle timeout.
    pub fn new(value: Duration) -> Result<Self, ConfigError> {
        if value < MINIMUM_METRICS_IDLE_TIMEOUT {
            return Err(ConfigError::InvalidObservabilityConfig {
                field: ObservabilityConfigField::MetricsIdleTimeout,
                reason: ConfigValidationErrorReason::MustBeAtLeastMinimum,
            });
        }

        Ok(Self(value))
    }

    /// Returns the timeout as a duration.
    pub fn as_duration(self) -> Duration {
        self.0
    }
}

impl TimeoutConfig {
    /// Constructs validated timeout configuration.
    pub fn new(request_timeout: RequestTimeout) -> Self {
        Self { request_timeout }
    }

    /// Returns the validated request timeout.
    pub fn request_timeout(&self) -> RequestTimeout {
        self.request_timeout
    }
}
