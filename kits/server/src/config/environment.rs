// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::str::FromStr;

use thiserror::Error;

use super::error::{ConfigError, EnvVarNameErrorReason};

include!("../generated/native/sdk_config_environment.rs");

impl EnvVarName {
    /// Constructs a validated environment variable name.
    pub fn new(value: &'static str) -> Result<Self, ConfigError> {
        if value.is_empty() {
            return Err(ConfigError::InvalidEnvVarName {
                reason: EnvVarNameErrorReason::Empty,
            });
        }

        if value
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
        {
            return Ok(Self(value));
        }

        Err(ConfigError::InvalidEnvVarName {
            reason: EnvVarNameErrorReason::InvalidCharacters,
        })
    }

    /// Returns the validated variable name.
    pub fn as_str(self) -> &'static str {
        self.0
    }
}

impl ServiceEnvironment {
    /// Returns whether the environment should be treated as production-like for
    /// configuration fail-closed behavior.
    pub fn is_production_like(self) -> bool {
        matches!(self, Self::Staging | Self::Prod)
    }
}

impl FromStr for ServiceEnvironment {
    type Err = ServiceEnvironmentParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        // Environment values are parsed case-insensitively so services can
        // accept conventional env-style uppercase values without duplicating
        // normalization logic at each call site.
        if value.eq_ignore_ascii_case("local") {
            Ok(Self::Local)
        } else if value.eq_ignore_ascii_case("dev") {
            Ok(Self::Dev)
        } else if value.eq_ignore_ascii_case("staging") {
            Ok(Self::Staging)
        } else if value.eq_ignore_ascii_case("prod") {
            Ok(Self::Prod)
        } else {
            Err(ServiceEnvironmentParseError::UnsupportedValue)
        }
    }
}
