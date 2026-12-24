// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use crate::error::{AppKitError, AppKitErrorReason, AppKitField};
use crate::name_validator::{NameValidation, validate_name};

const MAX_CONTRACT_NAME_BYTES: usize = 128;

include!("../generated/native/sdk_contract_name.rs");

impl AppContractName {
    /// Constructs a validated app contract name.
    pub fn new(value: impl Into<String>) -> Result<Self, AppKitError> {
        let value = value.into();
        validate_contract_name(value.as_str())?;

        Ok(Self(value))
    }

    /// Returns the validated contract name.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for AppContractName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("AppContractName")
            .field(&self.0)
            .finish()
    }
}

include!("../generated/native/app_contract_name.rs");

fn validate_contract_name(value: &str) -> Result<(), AppKitError> {
    if !value.as_bytes().first().is_some_and(u8::is_ascii_lowercase) {
        return Err(AppKitError::new(
            AppKitField::ContractName,
            AppKitErrorReason::InvalidCharacter,
        ));
    }

    let rules = NameValidation::new(b"-", b"-", MAX_CONTRACT_NAME_BYTES, false);
    validate_name(value, AppKitField::ContractName, &rules)
}

#[cfg(test)]
#[path = "name_tests.rs"]
mod tests;
