// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/mcp_sdk_headers.proto. Do not edit.

/// Host and browser origins allowed to reach the native MCP endpoint.
///
/// Browser origins are matched exactly against their serialized HTTP(S) form.
/// Requests without an Origin header may proceed to the host's authentication
/// policy. The native transport separately validates the destination authority.
#[derive(Clone, Default)]
pub struct McpEndpointPolicy {
    pub(crate) origins: Vec<String>,
    pub(crate) hosts: Option<Vec<Authority>>,
    pub(crate) limit: McpRequestLimit,
    pub(crate) body_read_timeout: BodyReadTimeout,
    pub(crate) invalid_arguments: Option<Arc<InvalidArguments>>,
}

/// A rejected host-owned MCP configuration setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("Invalid MCP endpoint policy ({0:?})")]
pub struct McpPolicyError(pub McpPolicyErrorReason);

/// Finite reasons for rejecting an MCP endpoint configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpPolicyErrorReason {
    /// A configured browser origin is not a serialized HTTP(S) origin.
    InvalidOrigin,
    /// An authority is invalid or the destination allowlist is empty.
    InvalidAuthority,
    /// The allowlist exceeds the maximum number of entries.
    TooManyEntries,
    /// The whole-body deadline is outside the supported range.
    InvalidBodyReadTimeout,
}

const _: fn(McpEndpointPolicy, &[&str]) -> Result<McpEndpointPolicy, McpPolicyError> =
    McpEndpointPolicy::with_origins;

const _: fn(McpEndpointPolicy, &[&str]) -> Result<McpEndpointPolicy, McpPolicyError> =
    McpEndpointPolicy::with_hosts;

const _: fn(McpEndpointPolicy, McpRequestLimit) -> McpEndpointPolicy =
    McpEndpointPolicy::with_request_limit;

const _: fn(McpEndpointPolicy, Duration) -> Result<McpEndpointPolicy, McpPolicyError> =
    McpEndpointPolicy::with_body_read_timeout;
