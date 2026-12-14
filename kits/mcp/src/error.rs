// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use axum::Json;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use rmcp::model::{ErrorCode, ErrorData, JsonRpcError, RequestId};

#[derive(Clone, Copy)]
pub(crate) enum RequestError {
    Authority,
    Origin,
    Method,
    Accept,
    ContentType,
    ProtocolVersion,
    BodyLimit,
    BodyFrameLimit,
    BodyTimeout,
    InvalidJson,
    InvalidRequest,
    InvalidParams,
    Busy,
    Internal,
}

impl RequestError {
    pub(crate) fn response(self, id: Option<RequestId>, stateful: bool) -> Response {
        let (status, code, message) = match self {
            Self::Authority => (StatusCode::FORBIDDEN, -32000, "Authority is not allowed"),
            Self::Origin => (StatusCode::FORBIDDEN, -32000, "Origin is not allowed"),
            Self::Method => (StatusCode::METHOD_NOT_ALLOWED, -32000, "Method not allowed"),
            Self::Accept => (
                StatusCode::NOT_ACCEPTABLE,
                -32000,
                "Unsupported Accept header",
            ),
            Self::ContentType => (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                -32000,
                "Expected application/json",
            ),
            Self::ProtocolVersion => (
                StatusCode::BAD_REQUEST,
                -32000,
                "Invalid MCP protocol version",
            ),
            Self::BodyLimit => (
                StatusCode::PAYLOAD_TOO_LARGE,
                -32000,
                "Request body too large",
            ),
            Self::BodyFrameLimit => (
                StatusCode::PAYLOAD_TOO_LARGE,
                -32000,
                "Too many request body frames",
            ),
            Self::BodyTimeout => (
                StatusCode::REQUEST_TIMEOUT,
                -32000,
                "Request body read timed out",
            ),
            Self::InvalidJson => (StatusCode::BAD_REQUEST, -32700, "Invalid JSON"),
            Self::InvalidRequest => (StatusCode::BAD_REQUEST, -32600, "Invalid request"),
            Self::InvalidParams => (StatusCode::OK, -32602, "Invalid parameters"),
            Self::Busy => (
                StatusCode::SERVICE_UNAVAILABLE,
                -32000,
                "Stream unavailable",
            ),
            Self::Internal => (StatusCode::INTERNAL_SERVER_ERROR, -32603, "Internal error"),
        };
        let error = JsonRpcError::new(id, ErrorData::new(ErrorCode(code), message, None));
        let mut response = (status, Json(error)).into_response();
        if matches!(self, Self::Method) {
            let allow = if stateful {
                "GET, POST, DELETE"
            } else {
                "POST"
            };
            response
                .headers_mut()
                .insert(header::ALLOW, HeaderValue::from_static(allow));
        }
        response
    }
}
