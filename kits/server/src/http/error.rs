// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use axum::http::StatusCode;
use reallyme_app_kit::http_contract as wire;

use super::response::JsonErrorResponse;

include!("../generated/native/error_code.rs");

include!("../generated/native/sdk_http_error.rs");

impl ErrorCode {
    /// Returns the stable HTTP status associated with this public error code.
    pub const fn http_status(self) -> StatusCode {
        match self {
            Self::BadRequest => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::Conflict => StatusCode::CONFLICT,
            Self::LengthRequired => StatusCode::LENGTH_REQUIRED,
            Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::UriTooLong => StatusCode::URI_TOO_LONG,
            Self::RequestHeaderFieldsTooLarge => StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE,
            Self::RequestTimeout => StatusCode::REQUEST_TIMEOUT,
            Self::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
            Self::ServiceUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::UnsupportedMediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::UnprocessableEntity => StatusCode::UNPROCESSABLE_ENTITY,
            Self::UpgradeRequired => StatusCode::UPGRADE_REQUIRED,
            Self::InternalServerError => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Returns the stable public message associated with this error code.
    pub const fn public_message(self) -> &'static str {
        match self {
            Self::BadRequest => "Bad request",
            Self::Unauthorized => "Unauthorized",
            Self::Forbidden => "Forbidden",
            Self::NotFound => "Not found",
            Self::MethodNotAllowed => "Method not allowed",
            Self::Conflict => "Conflict",
            Self::LengthRequired => "Length required",
            Self::PayloadTooLarge => "Payload too large",
            Self::UriTooLong => "URI too long",
            Self::RequestHeaderFieldsTooLarge => "Request headers too large",
            Self::RequestTimeout => "Request timeout",
            Self::TooManyRequests => "Too many requests",
            Self::ServiceUnavailable => "Service unavailable",
            Self::UnsupportedMediaType => "Unsupported media type",
            Self::UnprocessableEntity => "Unprocessable entity",
            Self::UpgradeRequired => "Upgrade required",
            Self::InternalServerError => "Internal server error",
        }
    }
}

impl PublicHttpError {
    /// Creates a stable public HTTP error from a predefined public code.
    pub const fn from_code(code: ErrorCode) -> Self {
        Self {
            status: code.http_status(),
            code,
        }
    }

    pub(crate) const fn from_status_with_code(status: StatusCode, code: ErrorCode) -> Self {
        Self { status, code }
    }

    /// Returns the stable transport status.
    pub const fn status(self) -> StatusCode {
        self.status
    }

    /// Returns the stable public code.
    pub const fn code(self) -> ErrorCode {
        self.code
    }

    /// Converts the mapping into a JSON transport response.
    pub fn into_response(self) -> JsonErrorResponse {
        JsonErrorResponse::from_public_error(self)
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
