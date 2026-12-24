// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/example_sdk_dto.proto. Do not edit.

const _: fn(&'static str) -> HelloResponse = HelloResponse::new;

impl HelloResponse {
    /// Returns the response body.
    pub const fn body(self) -> &'static str {
        self.body
    }
}
