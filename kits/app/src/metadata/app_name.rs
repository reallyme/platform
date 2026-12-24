// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use crate::error::{AppKitError, AppKitField};
use crate::name_validator::{NameValidation, validate_name};

const MAX_APP_NAME_BYTES: usize = 63;

include!("../generated/native/sdk_metadata_app_name.rs");

impl AppName {
    /// Constructs a validated app name.
    pub fn new(value: impl Into<String>) -> Result<Self, AppKitError> {
        let value = value.into();
        validate_dns_label(value.as_str(), AppKitField::AppName)?;

        Ok(Self(value))
    }

    /// Returns the app name.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for AppName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("AppName").field(&self.0).finish()
    }
}

include!("../generated/native/app_name.rs");

pub(crate) fn validate_dns_label(value: &str, field: AppKitField) -> Result<(), AppKitError> {
    let rules = NameValidation::new(b"-", b"-", MAX_APP_NAME_BYTES, false);
    validate_name(value, field, &rules)
}

#[cfg(test)]
#[path = "app_name_tests.rs"]
mod tests;
