// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{TestHttpErrorReason, TestRequest};
use axum::{Router, http::Method};
use std::time::Duration;

const DEFAULT_BODY_BYTES: usize = 2 * 1024 * 1024;
const MAXIMUM_BODY_BYTES: usize = 16 * 1024 * 1024;
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);
const MAXIMUM_TIMEOUT: Duration = Duration::from_secs(60);

include!("../../generated/native/sdk_http_testing_client.rs");

/// An in-process Router client with bounded request/response bodies and deadlines.
#[derive(Clone)]
pub struct TestServer {
    router: Router,
    maximum_body_bytes: usize,
    timeout: Duration,
}

impl TestServer {
    /// Uses a 2 MiB body budget and a ten-second whole-exchange deadline.
    pub fn new(router: Router) -> Self {
        Self {
            router,
            maximum_body_bytes: DEFAULT_BODY_BYTES,
            timeout: DEFAULT_TIMEOUT,
        }
    }

    /// Selects explicit nonzero limits up to 16 MiB and sixty seconds.
    pub fn with_limits(
        router: Router,
        body_bytes: usize,
        timeout: Duration,
    ) -> Result<Self, TestHttpErrorReason> {
        if body_bytes == 0
            || body_bytes > MAXIMUM_BODY_BYTES
            || timeout.is_zero()
            || timeout > MAXIMUM_TIMEOUT
        {
            return Err(TestHttpErrorReason::InvalidLimits);
        }
        Ok(Self {
            router,
            maximum_body_bytes: body_bytes,
            timeout,
        })
    }

    /// Builds a request. Construction errors are returned when sending it.
    pub fn request(&self, method: Method, path: &str) -> TestRequest {
        TestRequest::new(
            self.router.clone(),
            method,
            path,
            self.maximum_body_bytes,
            self.timeout,
        )
    }

    /// Builds a GET request.
    pub fn get(&self, path: &str) -> TestRequest {
        self.request(Method::GET, path)
    }

    /// Builds a POST request.
    pub fn post(&self, path: &str) -> TestRequest {
        self.request(Method::POST, path)
    }

    /// Builds an OPTIONS request.
    pub fn options(&self, path: &str) -> TestRequest {
        self.request(Method::OPTIONS, path)
    }
}
