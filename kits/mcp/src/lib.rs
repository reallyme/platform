// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Streamable HTTP for MCP tools, with stateless and opt-in session profiles.
//!
//! Hosts mount the returned router and attach their authentication middleware.
//! The tool handler can read the authenticated request extensions through RMCP's
//! request context. Configure host concurrency limits and use a tracing filter
//! with `rmcp=off` to exclude upstream request and result tracing from telemetry.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(feature = "native")]
mod body;
#[cfg(feature = "native")]
mod error;
#[cfg(feature = "native")]
mod headers;
mod inspect;
mod json;
mod limits;
#[cfg(feature = "native")]
mod router;
#[cfg(all(feature = "worker", target_arch = "wasm32"))]
mod wasm;

#[cfg(feature = "native")]
pub use headers::{McpEndpointPolicy, McpPolicyError, McpPolicyErrorReason};
pub use inspect::{McpRequestProfile, inspect_mcp_request};
pub use limits::{
    DEFAULT_MAX_REQUEST_BYTES, MAX_REQUEST_BYTES, McpLimitError, McpLimitErrorReason,
    McpRequestLimit,
};
pub use reallyme_app_kit::mcp_contract::RequestValidation;
#[cfg(feature = "native")]
pub use router::{stateful_mcp_router, stateless_mcp_router};

#[cfg(feature = "native")]
pub use reallyme_server_kit::runtime::AppHttpMountPath;

/// Native callback delivery for host-provisioned tool handlers.
#[cfg(feature = "webhook")]
pub use reallyme_server_kit::webhook;
