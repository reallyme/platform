// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::TestHttpErrorReason;
use axum::http::{HeaderMap, StatusCode, response::Parts};
use bytes::Bytes;

include!("../../generated/native/sdk_http_testing_response.rs");

include!("../../generated/native/sdk_http_testing_response_signatures.rs");

impl TestResponse {
    pub(super) fn new(parts: Parts, body: Bytes) -> Self {
        Self { parts, body }
    }

    /// Returns the status code.
    pub const fn status_code(&self) -> StatusCode {
        self.parts.status
    }

    /// Returns the response headers.
    pub const fn headers(&self) -> &HeaderMap {
        &self.parts.headers
    }

    /// Borrows response bytes without copying them.
    pub const fn as_bytes(&self) -> &Bytes {
        &self.body
    }

    /// Borrows UTF-8 text without allocating another body copy.
    pub fn text(&self) -> Result<&str, TestHttpErrorReason> {
        std::str::from_utf8(&self.body).map_err(|_| TestHttpErrorReason::InvalidUtf8)
    }
}

impl std::fmt::Debug for TestResponse {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestResponse")
            .field("status", &self.parts.status)
            .finish_non_exhaustive()
    }
}
