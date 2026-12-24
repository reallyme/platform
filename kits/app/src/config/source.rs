// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use crate::error::{AppKitError, AppKitErrorReason, AppKitField};

const MAX_CONFIG_SOURCE_NAME_BYTES: usize = 128;

include!("../generated/native/app_config_format.rs");

include!("../generated/documents/app_config_profile.rs");

include!("../generated/native/sdk_config_source.rs");

impl AppConfigProfile {
    /// Returns the conventional JSONC file name for this profile.
    pub const fn jsonc_file_name(self) -> &'static str {
        match self {
            Self::Local => "local.jsonc",
            Self::Staging => "staging.jsonc",
            Self::Prod => "prod.jsonc",
        }
    }
}

include!("../generated/native/app_config_source.rs");

impl AppConfigSource {
    /// Constructs a safe app config source descriptor.
    pub fn new(format: AppConfigFormat, name: impl Into<String>) -> Result<Self, AppKitError> {
        let name = name.into();

        if name.is_empty() {
            return Err(AppKitError::new(
                AppKitField::ConfigSource,
                AppKitErrorReason::Empty,
            ));
        }

        if name.len() > MAX_CONFIG_SOURCE_NAME_BYTES {
            return Err(AppKitError::new(
                AppKitField::ConfigSource,
                AppKitErrorReason::TooLong,
            ));
        }

        if name.chars().any(char::is_whitespace) {
            return Err(AppKitError::new(
                AppKitField::ConfigSource,
                AppKitErrorReason::InvalidCharacter,
            ));
        }

        Ok(Self { format, name })
    }

    /// Returns the source format.
    pub const fn format(&self) -> AppConfigFormat {
        self.format
    }

    /// Returns the safe source name.
    pub fn name(&self) -> &str {
        self.name.as_str()
    }
}

impl fmt::Debug for AppConfigSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AppConfigSource")
            .field("format", &self.format)
            .field("name", &self.name)
            .finish()
    }
}

#[cfg(test)]
#[path = "source_tests.rs"]
mod tests;
