// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/worker_sdk_fetch.proto. Do not edit.

/// Cloudflare fetch entrypoint for the example Worker.
#[wasm_bindgen(js_name = fetch)]
pub async fn fetch(
    request: web_sys::Request,
    #[wasm_bindgen(unchecked_param_type = "unknown")] bindings: JsValue,
) -> Result<web_sys::Response> {
    fetch_impl(request, bindings).await
}
