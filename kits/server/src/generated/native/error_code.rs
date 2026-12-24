// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.http.v1.HttpErrorCode. Do not edit.

/// Stable error codes exposed by infrastructure endpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// The request payload or parameters are invalid.
    BadRequest,
    /// Authentication is required or invalid.
    Unauthorized,
    /// The caller is authenticated but not permitted.
    Forbidden,
    /// The requested resource does not exist.
    NotFound,
    /// The HTTP method is not allowed for this route.
    MethodNotAllowed,
    /// The request conflicts with current resource state.
    Conflict,
    /// The request requires a body length.
    LengthRequired,
    /// The request body exceeds the configured limit.
    PayloadTooLarge,
    /// The request target exceeds the supported length.
    UriTooLong,
    /// The request headers exceed configured limits.
    RequestHeaderFieldsTooLarge,
    /// The request exceeded the configured timeout.
    RequestTimeout,
    /// The request exceeded a configured rate limit.
    TooManyRequests,
    /// The server is temporarily unable to accept more in-flight work.
    ServiceUnavailable,
    /// The caller sent an unsupported content type.
    UnsupportedMediaType,
    /// The request content could not be processed.
    UnprocessableEntity,
    /// The requested protocol upgrade is unsupported.
    UpgradeRequired,
    /// An unexpected server-side failure occurred.
    InternalServerError,
}

impl ErrorCode {
    pub(super) const fn wire_code(self) -> wire::HttpErrorCode {
        match self {
            Self::BadRequest => wire::HttpErrorCode::BadRequest,
            Self::Unauthorized => wire::HttpErrorCode::Unauthorized,
            Self::Forbidden => wire::HttpErrorCode::Forbidden,
            Self::NotFound => wire::HttpErrorCode::NotFound,
            Self::MethodNotAllowed => wire::HttpErrorCode::MethodNotAllowed,
            Self::Conflict => wire::HttpErrorCode::Conflict,
            Self::LengthRequired => wire::HttpErrorCode::LengthRequired,
            Self::PayloadTooLarge => wire::HttpErrorCode::PayloadTooLarge,
            Self::UriTooLong => wire::HttpErrorCode::UriTooLong,
            Self::RequestHeaderFieldsTooLarge => wire::HttpErrorCode::RequestHeaderFieldsTooLarge,
            Self::RequestTimeout => wire::HttpErrorCode::RequestTimeout,
            Self::TooManyRequests => wire::HttpErrorCode::TooManyRequests,
            Self::ServiceUnavailable => wire::HttpErrorCode::ServiceUnavailable,
            Self::UnsupportedMediaType => wire::HttpErrorCode::UnsupportedMediaType,
            Self::UnprocessableEntity => wire::HttpErrorCode::UnprocessableEntity,
            Self::UpgradeRequired => wire::HttpErrorCode::UpgradeRequired,
            Self::InternalServerError => wire::HttpErrorCode::InternalServerError,
        }
    }
}

/// Trait for mapping internal errors through a stable public HTTP error layer.
///
/// Implementations must return only stable, public classifications. They must
/// not expose internal messages, downstream server names, request bodies,
/// credentials, stack traces, or other diagnostic detail through the public
/// response. Rich internal detail belongs in typed errors and safe structured
/// logs, not in transport contracts.
pub trait ToHttpErrorResponse {
    /// Returns the stable public HTTP error classification.
    fn public_http_error(&self) -> PublicHttpError;

    /// Builds the stable public JSON error response.
    fn to_http_error_response(&self) -> JsonErrorResponse {
        self.public_http_error().into_response()
    }
}

impl serde::Serialize for ErrorCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.wire_code(), serializer)
    }
}
