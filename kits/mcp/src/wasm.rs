// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use wasm_bindgen::prelude::wasm_bindgen;
use zeroize::Zeroizing;

use crate::inspect::{McpRequestProfile, inspect_mcp_request};
use crate::{DEFAULT_MAX_REQUEST_BYTES, MAX_REQUEST_BYTES, McpRequestLimit, RequestValidation};

#[wasm_bindgen(js_name = inspectMcpRequest)]
pub fn inspect_mcp_request_wasm(
    bytes: Box<[u8]>,
    limit: u32,
    stateful: bool,
    version_header: Option<String>,
) -> i32 {
    // The generated binding copies bytes into Wasm memory. Clear that copy
    // before returning ownership of the allocation to the allocator.
    let bytes = Zeroizing::new(bytes);
    let profile = if stateful {
        McpRequestProfile::Stateful
    } else {
        McpRequestProfile::Stateless
    };
    match McpRequestLimit::new(limit) {
        Ok(limit) => inspect_mcp_request(&bytes, limit, profile, version_header.as_deref()) as i32,
        Err(_) => RequestValidation::Unspecified as i32,
    }
}

#[wasm_bindgen(js_name = mcpDefaultRequestBytes)]
pub fn default_request_bytes() -> u32 {
    DEFAULT_MAX_REQUEST_BYTES
}

#[wasm_bindgen(js_name = mcpMaximumRequestBytes)]
pub fn maximum_request_bytes() -> u32 {
    MAX_REQUEST_BYTES
}
