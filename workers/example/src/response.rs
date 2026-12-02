// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use buffa::Message as _;
use reallyme_app_kit::adapters::http::worker::{Response, ResponseBuilder, Result};
use reallyme_example_contract::generated::proto::reallyme::example::v1::HelloResponse;

use crate::error::{METHOD_NOT_ALLOWED_MESSAGE, WorkerConnectErrorCode, WorkerPublicErrorCode};
use reallyme_app_kit::http_contract::{
    ConnectErrorBody, ErrorDetail, HealthStatus, HttpErrorBody, HttpErrorEnvelope,
    WorkerHealthResponse,
};

const CACHE_CONTROL_NO_STORE: &str = "no-store";
const CONTENT_SECURITY_POLICY_API: &str =
    "default-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkerRouteResponse {
    PlainHello(&'static str),
    ConnectHello(&'static str),
}

impl WorkerRouteResponse {
    pub(crate) fn into_worker_response(self) -> Result<Response> {
        match self {
            Self::PlainHello(message) => Response::from_json(&hello_message(message)),
            Self::ConnectHello(message) => ResponseBuilder::new()?
                .with_header("content-type", "application/proto")?
                .fixed(hello_message(message).encode_to_vec()),
        }
    }
}

pub(crate) fn method_not_allowed_response(allow: &'static str) -> Result<Response> {
    let mut response = stable_error_response(
        WorkerPublicErrorCode::MethodNotAllowed,
        METHOD_NOT_ALLOWED_MESSAGE,
        405,
    )?;
    response.headers_mut().set("allow", allow)?;
    Ok(response)
}

pub(crate) fn connect_error_response(
    code: WorkerConnectErrorCode,
    message: &'static str,
    status: u16,
) -> Result<Response> {
    connect_error_response_with_detail(code, message, status, None)
}

pub(crate) fn connect_error_response_with_detail(
    code: WorkerConnectErrorCode,
    message: &'static str,
    status: u16,
    detail: Option<ErrorDetail>,
) -> Result<Response> {
    Response::json_with_status(
        &ConnectErrorBody {
            code: code.into(),
            message: message.to_owned(),
            details: detail.into_iter().collect(),
            ..Default::default()
        },
        status,
    )
}

pub(crate) fn stable_error_response_with_detail(
    code: WorkerPublicErrorCode,
    message: &'static str,
    status: u16,
    detail: Option<ErrorDetail>,
) -> Result<Response> {
    Response::json_with_status(
        &http_error_envelope_with_detail(code, message, detail),
        status,
    )
}

pub(crate) fn connect_unsupported_media_type_response() -> Result<Response> {
    ResponseBuilder::new()?
        .with_header("accept-post", "application/proto")?
        .with_status(415)
        .empty()
}

pub(crate) fn stable_error_response(
    code: WorkerPublicErrorCode,
    message: &'static str,
    status: u16,
) -> Result<Response> {
    Response::json_with_status(&http_error_envelope(code, message), status)
}

pub(crate) fn with_standard_worker_headers(mut response: Response) -> Result<Response> {
    let headers = response.headers_mut();

    // Keep host-level hardening close to the Worker host boundary. App cores
    // should not know whether a response is served by Cloudflare Workers,
    // or a native server. HSTS is intentionally left to
    // Cloudflare zone/origin policy because this example also runs under
    // plaintext `wrangler dev`.
    headers.set("x-content-type-options", "nosniff")?;
    headers.set("referrer-policy", "no-referrer")?;
    headers.set("content-security-policy", CONTENT_SECURITY_POLICY_API)?;
    headers.set("cache-control", CACHE_CONTROL_NO_STORE)?;

    Ok(response)
}

pub(crate) fn hello_message(message: &str) -> HelloResponse {
    HelloResponse {
        message: message.trim_end_matches('\n').to_owned(),
        ..Default::default()
    }
}

pub(crate) fn http_error_envelope(code: WorkerPublicErrorCode, message: &str) -> HttpErrorEnvelope {
    http_error_envelope_with_detail(code, message, None)
}

pub(crate) fn http_error_envelope_with_detail(
    code: WorkerPublicErrorCode,
    message: &str,
    detail: Option<ErrorDetail>,
) -> HttpErrorEnvelope {
    HttpErrorEnvelope {
        error: HttpErrorBody {
            code: code.into(),
            message: message.to_owned(),
            details: detail.into_iter().collect(),
            ..Default::default()
        }
        .into(),
        ..Default::default()
    }
}

pub(crate) fn worker_health_response() -> Result<Response> {
    Response::from_json(&WorkerHealthResponse {
        status: HealthStatus::Ok.into(),
        ..Default::default()
    })
}
