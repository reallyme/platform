// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use thiserror::Error;

include!("../generated/native/sdk_ports_timeout.rs");

impl AppPortTimeout {
    /// Constructs a timeout from a non-zero duration.
    pub const fn new(value: Duration) -> Result<Self, AppPortTimeoutError> {
        if value.is_zero() {
            return Err(AppPortTimeoutError::Zero);
        }

        Ok(Self(value))
    }

    /// Returns the timeout duration.
    pub const fn duration(self) -> Duration {
        self.0
    }
}

#[cfg(test)]
#[path = "timeout_tests.rs"]
mod tests;
