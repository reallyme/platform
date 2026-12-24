// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_testing_error.proto. Do not edit.

/// Safe errors from the in-process HTTP test transport.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum TestHttpErrorReason {
    /// A configured bound is invalid.
    #[error("invalid HTTP test limits")]
    InvalidLimits,
    /// The request URI, headers or body could not be constructed.
    #[error("invalid HTTP test request")]
    InvalidRequest,
    /// A request or response body exceeded its explicit byte budget.
    #[error("HTTP test body limit exceeded")]
    BodyTooLarge,
    /// Too many frames were returned without completing the response.
    #[error("HTTP test response frame limit exceeded")]
    FrameLimitExceeded,
    /// A bounded allocation could not be reserved.
    #[error("HTTP test allocation failed")]
    AllocationFailed,
    /// Dispatch or response streaming exceeded the deadline.
    #[error("HTTP test deadline exceeded")]
    Timeout,
    /// The response stream failed.
    #[error("HTTP test response read failed")]
    ReadFailed,
    /// JSON encoding or decoding failed.
    #[error("HTTP test JSON conversion failed")]
    InvalidJson,
    /// A response is not UTF-8 text.
    #[error("HTTP test response is not UTF-8")]
    InvalidUtf8,
}
