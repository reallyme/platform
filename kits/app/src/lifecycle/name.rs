// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use crate::error::{AppKitError, AppKitField};
use crate::metadata::validate_dns_label;

include!("../generated/native/sdk_lifecycle_name.rs");

impl AppLifecycleName {
    /// Constructs a validated lifecycle item name.
    pub fn new(value: impl Into<String>) -> Result<Self, AppKitError> {
        let value = value.into();
        validate_dns_label(value.as_str(), AppKitField::LifecycleName)?;

        Ok(Self(value))
    }

    /// Returns the lifecycle item name.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for AppLifecycleName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("AppLifecycleName")
            .field(&self.0)
            .finish()
    }
}

include!("../generated/native/app_lifecycle_name.rs");
