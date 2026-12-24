// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

include!("generated/native/sdk_error.rs");

impl ValkeyCommandErrorReason {
    /// Returns conservative retry guidance for this failure category.
    pub const fn retry_hint(self) -> ValkeyRetryHint {
        match self {
            Self::ConnectionUnavailable => ValkeyRetryHint::RetryIdempotentOperationAfterBackoff,
            Self::Timeout => ValkeyRetryHint::RetryIdempotentOperation,
            Self::Rejected | Self::InvalidResponse => ValkeyRetryHint::DoNotRetry,
        }
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
