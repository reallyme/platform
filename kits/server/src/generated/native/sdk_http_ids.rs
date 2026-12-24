// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_ids.proto. Do not edit.

/// Identifier parsing and formatting failures for request and trace headers.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum IdentifierHeaderError {
    /// The header value is not valid visible ASCII text.
    #[error("identifier header value is not valid ascii")]
    InvalidAscii,
    /// The header value is not a valid UUID.
    #[error("identifier header value is not a valid uuid")]
    InvalidUuid,
}

const _: fn(RequestId) -> Result<HeaderValue, IdentifierHeaderError> = RequestId::to_header_value;

const _: fn(TraceId) -> Result<HeaderValue, IdentifierHeaderError> = TraceId::to_header_value;

const _: fn(&HeaderMap) -> Option<RequestId> = self::request_id_from_headers;

const _: fn(&HeaderMap) -> Option<TraceId> = self::trace_id_from_headers;

const _: fn(&Extensions) -> Option<RequestId> = self::request_id_from_extensions;

const _: fn(&Extensions) -> Option<TraceId> = self::trace_id_from_extensions;

/// Standard request identifier header.
pub const X_REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

/// Standard trace identifier header.
pub const X_TRACE_ID: HeaderName = HeaderName::from_static("x-trace-id");
