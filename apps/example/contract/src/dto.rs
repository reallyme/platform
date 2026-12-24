// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

include!("generated/native/hello_request.rs");

include!("generated/native/hello_response.rs");

include!("generated/native/sdk_dto.rs");

impl HelloResponse {
    /// Constructs a hello response.
    pub const fn new(body: &'static str) -> Self {
        Self { body }
    }
}
