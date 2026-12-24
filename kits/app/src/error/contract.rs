// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use crate::auth::validate_symbolic_name;

use super::{AppKitError, AppKitField};

const MAX_APP_ERROR_CODE_BYTES: usize = 128;

include!("../generated/native/sdk_error_contract.rs");

impl AppErrorCode {
    /// Constructs a validated app error code.
    pub fn new(value: impl Into<String>) -> Result<Self, AppKitError> {
        let value = value.into();
        validate_symbolic_name(
            value.as_str(),
            AppKitField::ErrorCode,
            MAX_APP_ERROR_CODE_BYTES,
        )?;

        Ok(Self(value))
    }

    /// Returns the validated error code.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for AppErrorCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("AppErrorCode")
            .field(&self.0)
            .finish()
    }
}

include!("../generated/native/app_error_code.rs");

include!("../generated/native/app_error_category.rs");

include!("../generated/native/app_error_retry_disposition.rs");

include!("../generated/native/app_error_contract.rs");

impl AppErrorContract {
    /// Constructs an app error contract.
    pub const fn new(
        code: AppErrorCode,
        category: AppErrorCategory,
        retry: AppErrorRetryDisposition,
    ) -> Self {
        Self {
            code,
            category,
            retry,
        }
    }

    /// Returns the stable app error code.
    pub const fn code(&self) -> &AppErrorCode {
        &self.code
    }

    /// Returns the stable app error category.
    pub const fn category(&self) -> AppErrorCategory {
        self.category
    }

    /// Returns retry guidance.
    pub const fn retry(&self) -> AppErrorRetryDisposition {
        self.retry
    }
}

#[cfg(test)]
#[path = "contract_tests.rs"]
mod tests;
