// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use reallyme_app_kit::adapters::http::worker::{Request, Result, WorkerHttpErrorReason};
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use crate::environment::Env;
use crate::error::{INTERNAL_ERROR_MESSAGE, INVALID_REQUEST_MESSAGE, WorkerPublicErrorCode};
use crate::response::{stable_error_response, with_standard_worker_headers};
use crate::routing::route_worker_request;

/// Cloudflare fetch entrypoint; application data is decoded by its protobuf owner.
#[wasm_bindgen(js_name = fetch)]
pub async fn fetch(
    request: web_sys::Request,
    #[wasm_bindgen(unchecked_param_type = "unknown")] bindings: JsValue,
) -> Result<web_sys::Response> {
    let response = match (Request::from_web(request), Env::new(bindings)) {
        (Ok(mut request), Ok(env)) => route_worker_request(&mut request, &env).await,
        (Err(WorkerHttpErrorReason::InvalidRequest), _) => stable_error_response(
            WorkerPublicErrorCode::BadRequest,
            INVALID_REQUEST_MESSAGE,
            400,
        ),
        _ => stable_error_response(
            WorkerPublicErrorCode::InternalServerError,
            INTERNAL_ERROR_MESSAGE,
            500,
        ),
    }?;
    with_standard_worker_headers(response).map(|response| response.into_web())
}
