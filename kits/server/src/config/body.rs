// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::num::NonZeroUsize;

use super::error::{BodyLimitConfigField, ConfigError, ConfigValidationErrorReason};

include!("../generated/native/sdk_config_body.rs");

impl RequestBodyLimitBytes {
    /// Constructs a validated request body limit.
    pub fn new(value: usize) -> Result<Self, ConfigError> {
        match NonZeroUsize::new(value) {
            Some(value) => Ok(Self(value)),
            None => Err(ConfigError::InvalidBodyLimitConfig {
                field: BodyLimitConfigField::RequestBodyLimitBytes,
                reason: ConfigValidationErrorReason::MustBeGreaterThanZero,
            }),
        }
    }

    /// Returns the body limit in bytes.
    pub fn as_usize(self) -> usize {
        self.0.get()
    }
}

impl BodyLimitConfig {
    /// Constructs validated body-limit configuration.
    pub fn new(request_body_limit: RequestBodyLimitBytes) -> Self {
        Self { request_body_limit }
    }

    /// Returns the validated request body limit.
    pub fn request_body_limit(&self) -> RequestBodyLimitBytes {
        self.request_body_limit
    }
}
