// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_response.proto. Do not edit.

const _: fn(&JsonErrorBody) -> ErrorCode = JsonErrorBody::code;

const _: fn(&JsonErrorBody) -> &'static str = JsonErrorBody::message;

const _: fn(&JsonErrorBody) -> Option<RequestId> = JsonErrorBody::request_id;

const _: fn(&JsonErrorEnvelope) -> &JsonErrorBody = JsonErrorEnvelope::error;

const _: fn(PublicHttpError) -> JsonErrorResponse = JsonErrorResponse::from_public_error;

const _: fn(JsonErrorResponse, wire::ErrorDetail) -> JsonErrorResponse =
    JsonErrorResponse::with_detail;

const _: fn() -> JsonErrorResponse = JsonErrorResponse::bad_request;

const _: fn() -> JsonErrorResponse = JsonErrorResponse::payload_too_large;

const _: fn() -> JsonErrorResponse = JsonErrorResponse::request_headers_too_large;

const _: fn() -> JsonErrorResponse = JsonErrorResponse::request_timeout;

const _: fn() -> JsonErrorResponse = JsonErrorResponse::service_unavailable;

const _: fn() -> JsonErrorResponse = JsonErrorResponse::internal_server_error;

const _: fn() -> JsonErrorResponse = JsonErrorResponse::not_found;

const _: fn() -> JsonErrorResponse = JsonErrorResponse::method_not_allowed;

const _: fn(JsonErrorResponse, RequestId) -> JsonErrorResponse = JsonErrorResponse::with_request_id;

const _: fn(JsonErrorResponse, Option<RequestId>) -> JsonErrorResponse =
    JsonErrorResponse::with_optional_request_id;

const _: fn(&JsonErrorResponse) -> StatusCode = JsonErrorResponse::status;

const _: fn(&JsonErrorResponse) -> &JsonErrorEnvelope = JsonErrorResponse::body;
