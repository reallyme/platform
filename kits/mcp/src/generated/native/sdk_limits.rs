// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/mcp_sdk_limits.proto. Do not edit.

/// Validated per-endpoint byte budget.
#[derive(Clone, Copy)]
pub struct McpRequestLimit(u32);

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

const _: fn(u32) -> Result<McpRequestLimit, McpLimitError> = McpRequestLimit::new;

const _: fn(McpRequestLimit) -> u32 = McpRequestLimit::bytes;

/// Default maximum size of a stateless MCP request, including its envelope.
pub const DEFAULT_MAX_REQUEST_BYTES: u32 = 32768;

/// Deployments with larger generated request shapes may raise the limit up to this value.
pub const MAX_REQUEST_BYTES: u32 = 2097152;
