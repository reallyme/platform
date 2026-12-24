// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/mcp_sdk_wasm.proto. Do not edit.

#[wasm_bindgen(js_name = inspectMcpRequest)]
pub fn inspect_mcp_request_wasm(
    bytes: Box<[u8]>,
    limit: u32,
    stateful: bool,
    version_header: Option<String>,
) -> i32 {
    inspect_mcp_request_wasm_impl(bytes, limit, stateful, version_header)
}

#[wasm_bindgen(js_name = mcpDefaultRequestBytes)]
pub fn default_request_bytes() -> u32 {
    default_request_bytes_impl()
}

#[wasm_bindgen(js_name = mcpMaximumRequestBytes)]
pub fn maximum_request_bytes() -> u32 {
    maximum_request_bytes_impl()
}
