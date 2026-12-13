// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

/// Default maximum size of a stateless MCP request, including its envelope.
pub const DEFAULT_MAX_REQUEST_BYTES: u32 = 32 * 1024;

/// Deployments with larger generated request shapes may raise the limit up to this value.
pub const MAX_REQUEST_BYTES: u32 = 2 * 1024 * 1024;

/// Validated per-endpoint byte budget.
#[derive(Clone, Copy)]
pub struct McpRequestLimit(u32);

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

/// A rejected MCP request size configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("Invalid MCP request size limit ({0:?})")]
pub struct McpLimitError(pub McpLimitErrorReason);

/// Finite reasons for rejecting a request size limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpLimitErrorReason {
    /// The budget is zero or exceeds the supported maximum.
    OutsideSupportedRange,
}
