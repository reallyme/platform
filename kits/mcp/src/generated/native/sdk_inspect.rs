// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/mcp_sdk_inspect.proto. Do not edit.

/// Session profile used by both MCP adapters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpRequestProfile {
    /// Independent JSON requests without server-initiated exchanges.
    Stateless,
    /// Legacy session lifecycle, including replies to server requests.
    Stateful,
}

type InspectMcpRequestSignature =
    fn(&[u8], McpRequestLimit, McpRequestProfile, Option<&str>) -> RequestValidation;
const _: InspectMcpRequestSignature = self::inspect_mcp_request;
