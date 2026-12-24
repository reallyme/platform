// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use crate::error::{AppKitError, AppKitField};
use crate::name_validator::{NameValidation, validate_name};

const MAX_PERMISSION_NAME_BYTES: usize = 128;

include!("../generated/native/sdk_auth_permission.rs");

impl AppPermissionName {
    /// Constructs a validated app permission name.
    pub fn new(value: impl Into<String>) -> Result<Self, AppKitError> {
        let value = value.into();
        validate_symbolic_name(
            value.as_str(),
            AppKitField::PermissionName,
            MAX_PERMISSION_NAME_BYTES,
        )?;

        Ok(Self(value))
    }

    /// Returns the validated permission name.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for AppPermissionName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("AppPermissionName")
            .field(&self.0)
            .finish()
    }
}

include!("../generated/native/app_permission_name.rs");

impl AppPermission {
    /// Constructs a permission from a validated permission name.
    pub const fn new(name: AppPermissionName) -> Self {
        Self { name }
    }

    /// Returns the permission name.
    pub const fn name(&self) -> &AppPermissionName {
        &self.name
    }
}

pub(crate) fn validate_symbolic_name(
    value: &str,
    field: AppKitField,
    max_len: usize,
) -> Result<(), AppKitError> {
    let rules = NameValidation::new(b"-_.", b"-_.", max_len, true);
    validate_name(value, field, &rules)
}

#[cfg(test)]
#[path = "permission_tests.rs"]
mod tests;
