// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! OAuth wire models shared by native and edge MCP resource servers.

#[allow(missing_docs)]
#[path = "generated/mcp/mod.rs"]
mod generated;

pub use generated::reallyme::platform::mcp::v1::{
    ProtectedResourceMetadata, RequestValidation, TokenIntrospection, TokenIntrospectionRequest,
};

#[cfg(test)]
mod tests;
