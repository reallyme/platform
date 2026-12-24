// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::error::ConfigError;
#[cfg(not(feature = "http3"))]
use super::error::{ConfigValidationErrorReason, Http3ServerConfigField};

include!("../generated/native/sdk_config_http3.rs");

impl Http3ServerConfig {
    /// Returns HTTP/3 disabled.
    pub const fn disabled() -> Self {
        Self { enabled: false }
    }

    /// Attempts to enable HTTP/3 over QUIC.
    ///
    /// Returns an unsupported protocol error in builds without `http3`.
    pub fn enable() -> Result<Self, ConfigError> {
        #[cfg(feature = "http3")]
        {
            Ok(Self { enabled: true })
        }
        #[cfg(not(feature = "http3"))]
        Err(ConfigError::InvalidHttp3ServerConfig {
            field: Http3ServerConfigField::Enabled,
            reason: ConfigValidationErrorReason::UnsupportedProtocol,
        })
    }

    /// Returns whether HTTP/3 over QUIC is enabled.
    pub const fn enabled(self) -> bool {
        self.enabled
    }
}

impl Default for Http3ServerConfig {
    fn default() -> Self {
        Self::disabled()
    }
}

#[cfg(test)]
#[path = "http3_tests.rs"]
mod tests;
