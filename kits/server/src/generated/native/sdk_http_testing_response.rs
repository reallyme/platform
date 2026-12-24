// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_testing_response.proto. Do not edit.

/// A bounded HTTP test response whose body storage is erased when its last owner drops.
pub struct TestResponse {
    parts: Parts,
    body: Bytes,
}

impl TestResponse {
    /// Decodes a JSON response into the requested type.
    pub fn json<T: serde::de::DeserializeOwned>(&self) -> Result<T, TestHttpErrorReason> {
        serde_json::from_slice(&self.body).map_err(|_| TestHttpErrorReason::InvalidJson)
    }
}
