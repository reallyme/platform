// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_http_native_request.proto. Do not edit.

const _: fn(usize, usize) -> Result<HttpsExchangeLimits, HttpsTransportError> =
    HttpsExchangeLimits::new;

const _: fn(&'static str, usize) -> Result<CapturedResponseHeader, HttpsTransportError> =
    CapturedResponseHeader::new;

impl HttpsExchangeLimits {
    /// Platform hard ceiling for a request body.
    pub const MAXIMUM_REQUEST_BYTES: usize = MAXIMUM_HTTPS_REQUEST_BYTES;

    /// Platform hard ceiling for a response body.
    pub const MAXIMUM_RESPONSE_BYTES: usize = MAXIMUM_HTTPS_RESPONSE_BYTES;
}

impl<'a> BoundedHttpsRequest<'a> {
    /// Platform hard ceiling for an encoded relative request target.
    pub const MAXIMUM_TARGET_BYTES: usize = MAXIMUM_ENCODED_TARGET_BYTES;
}
