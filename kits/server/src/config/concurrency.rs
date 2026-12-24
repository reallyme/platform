// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::error::{ConcurrencyLimitConfigField, ConfigError, ConfigValidationErrorReason};
use thiserror::Error;

include!("../generated/native/sdk_config_concurrency.rs");

include!("../generated/documents/connection_limit_config.rs");

impl ConnectionLimitError {
    /// Returns a stable reason without exposing a raw configuration value.
    pub const fn reason(self) -> ConnectionLimitErrorReason {
        self.reason
    }
}

impl ConnectionLimitConfig {
    /// The global bound remains in force for trusted proxies and local sidecars.
    pub const fn secure_defaults() -> Self {
        Self {
            max_live: RuntimeConcurrencyLimit::new_unchecked(2_048),
            max_per_source: RuntimeConcurrencyLimit::new_unchecked(64),
        }
    }

    /// Constructs bounds with a per-source limit no greater than the global limit.
    pub fn new(max_live: usize, max_per_source: usize) -> Result<Self, ConnectionLimitError> {
        if max_live == 0 {
            return Err(ConnectionLimitError {
                reason: ConnectionLimitErrorReason::ZeroGlobal,
            });
        }
        if max_per_source == 0 {
            return Err(ConnectionLimitError {
                reason: ConnectionLimitErrorReason::ZeroPerSource,
            });
        }
        if max_live > MAX_IN_FLIGHT_REQUEST_LIMIT_VALUE
            || max_per_source > MAX_IN_FLIGHT_REQUEST_LIMIT_VALUE
        {
            return Err(ConnectionLimitError {
                reason: ConnectionLimitErrorReason::AboveMaximum,
            });
        }
        if max_per_source > max_live {
            return Err(ConnectionLimitError {
                reason: ConnectionLimitErrorReason::PerSourceExceedsGlobal,
            });
        }
        Ok(Self {
            max_live: RuntimeConcurrencyLimit::new_unchecked(max_live),
            max_per_source: RuntimeConcurrencyLimit::new_unchecked(max_per_source),
        })
    }

    /// Maximum concurrent connections admitted by the listener.
    pub const fn max_live(self) -> usize {
        self.max_live.as_usize()
    }

    /// Maximum concurrent connections from an untrusted source network.
    pub const fn max_per_source(self) -> usize {
        self.max_per_source.as_usize()
    }
}

impl RuntimeConcurrencyLimit {
    /// Constructs a validated runtime concurrency limit.
    pub fn new(value: usize, field: ConcurrencyLimitConfigField) -> Result<Self, ConfigError> {
        if value == 0 {
            return Err(ConfigError::InvalidConcurrencyLimitConfig {
                field,
                reason: ConfigValidationErrorReason::MustBeGreaterThanZero,
            });
        }

        if value > MAX_IN_FLIGHT_REQUEST_LIMIT_VALUE {
            return Err(ConfigError::InvalidConcurrencyLimitConfig {
                field,
                reason: ConfigValidationErrorReason::MustBeLessThanOrEqualToMaximum,
            });
        }

        Ok(Self(value))
    }

    /// Returns the validated concurrency limit.
    pub const fn as_usize(self) -> usize {
        self.0
    }

    /// Returns the enforcement model for this limit.
    pub const fn enforcement(self) -> ResourceLimitEnforcement {
        let _value = self.0;

        ResourceLimitEnforcement::ExactFailClosed
    }

    const fn new_unchecked(value: usize) -> Self {
        Self(value)
    }
}

#[cfg(test)]
#[path = "concurrency_tests.rs"]
mod tests;
