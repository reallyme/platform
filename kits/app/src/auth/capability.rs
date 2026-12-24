// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use crate::error::{AppKitError, AppKitField};

use super::validate_symbolic_name;

const MAX_CAPABILITY_NAME_BYTES: usize = 128;

include!("../generated/native/sdk_auth_capability.rs");

impl AppCapabilityName {
    /// Constructs a validated app capability name.
    pub fn new(value: impl Into<String>) -> Result<Self, AppKitError> {
        let value = value.into();
        validate_symbolic_name(
            value.as_str(),
            AppKitField::CapabilityName,
            MAX_CAPABILITY_NAME_BYTES,
        )?;

        Ok(Self(value))
    }

    /// Returns the capability name.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for AppCapabilityName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("AppCapabilityName")
            .field(&self.0)
            .finish()
    }
}

include!("../generated/native/app_capability_name.rs");

impl AppCapability {
    /// Constructs a capability from a validated capability name.
    pub const fn new(name: AppCapabilityName) -> Self {
        Self { name }
    }

    /// Returns the capability name.
    pub const fn name(&self) -> &AppCapabilityName {
        &self.name
    }
}

#[cfg(test)]
#[path = "capability_tests.rs"]
mod tests;
