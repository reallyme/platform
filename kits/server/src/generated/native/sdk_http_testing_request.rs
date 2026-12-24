// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_testing_request.proto. Do not edit.

/// A single HTTP exchange; sending returns typed transport failures.
pub struct TestRequest {
    router: Router,
    request: http::request::Builder,
    body: Option<SensitiveBody>,
    maximum: usize,
    timeout: Duration,
    error: Option<TestHttpErrorReason>,
}

impl TestRequest {
    /// Serializes a JSON body without exceeding the configured body budget.
    pub fn json(mut self, value: &impl serde::Serialize) -> Self {
        let result = SensitiveBody::new(self.maximum).and_then(|mut body| {
            serde_json::to_writer(&mut body, value).map_err(|error| {
                match error.io_error_kind() {
                    Some(std::io::ErrorKind::FileTooLarge) => TestHttpErrorReason::BodyTooLarge,
                    _ => TestHttpErrorReason::InvalidJson,
                }
            })?;
            Ok(body)
        });
        self.set_body(result);
        self.add_header(http::header::CONTENT_TYPE, "application/json")
    }
}
