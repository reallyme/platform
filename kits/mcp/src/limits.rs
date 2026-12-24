// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

include!("generated/native/sdk_limits.rs");

impl McpRequestLimit {
    /// # Errors
    ///
    /// Returns an error if the budget is zero or exceeds the kit's maximum.
    pub fn new(bytes: u32) -> Result<Self, McpLimitError> {
        if (1..=MAX_REQUEST_BYTES).contains(&bytes) {
            Ok(Self(bytes))
        } else {
            Err(McpLimitError(McpLimitErrorReason::OutsideSupportedRange))
        }
    }

    /// Returns the configured byte budget.
    pub fn bytes(self) -> u32 {
        self.0
    }
}

impl Default for McpRequestLimit {
    fn default() -> Self {
        Self(DEFAULT_MAX_REQUEST_BYTES)
    }
}
