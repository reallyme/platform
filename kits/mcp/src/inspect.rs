// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use reallyme_app_kit::mcp_contract::RequestValidation;

use crate::json::{Inspection, InspectionError, inspect};
use crate::limits::McpRequestLimit;

/// Session profile used by both MCP adapters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpRequestProfile {
    /// Independent JSON requests without server-initiated exchanges.
    Stateless,
    /// Legacy session lifecycle, including replies to server requests.
    Stateful,
}

/// Inspect a bounded raw MCP request before the transport decodes it.
///
/// The returned Protobuf enum is suitable for a Worker Wasm binding. It never
/// retains or exposes any of the request contents.
pub fn inspect_mcp_request(
    body: &[u8],
    limit: McpRequestLimit,
    profile: McpRequestProfile,
    version_header: Option<&str>,
) -> RequestValidation {
    match inspect(
        body,
        limit.bytes(),
        profile,
        version_header,
        common_protocol_version,
    ) {
        Ok(Inspection::Request(_id)) => RequestValidation::Accepted,
        Ok(Inspection::OneWay) => RequestValidation::Accepted,
        Err(InspectionError::MalformedJson) => RequestValidation::MalformedJson,
        Err(InspectionError::InvalidEnvelope) => RequestValidation::InvalidRequest,
        Ok(Inspection::InvalidToolArguments(call)) => {
            // The Worker SDK recovers the RPC identity from its envelope.
            // Only the classification crosses the Wasm boundary.
            let _ = call;
            RequestValidation::InvalidToolArguments
        }
        Err(InspectionError::ProtocolVersion) => RequestValidation::InvalidProtocolVersion,
        Err(InspectionError::TooLarge) => RequestValidation::TooLarge,
    }
}

// The pinned Worker SDK and RMCP both support these Streamable HTTP revisions.
pub(crate) fn common_protocol_version(version: &str) -> bool {
    matches!(version, "2025-03-26" | "2025-06-18" | "2025-11-25")
}
