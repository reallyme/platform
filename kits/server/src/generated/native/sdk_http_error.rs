// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_error.proto. Do not edit.

/// Stable public HTTP error mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicHttpError {
    status: StatusCode,
    code: ErrorCode,
}

const _: fn(ErrorCode) -> StatusCode = ErrorCode::http_status;

const _: fn(ErrorCode) -> &'static str = ErrorCode::public_message;

const _: fn(ErrorCode) -> PublicHttpError = PublicHttpError::from_code;

const _: fn(PublicHttpError) -> StatusCode = PublicHttpError::status;

const _: fn(PublicHttpError) -> ErrorCode = PublicHttpError::code;

const _: fn(PublicHttpError) -> JsonErrorResponse = PublicHttpError::into_response;
