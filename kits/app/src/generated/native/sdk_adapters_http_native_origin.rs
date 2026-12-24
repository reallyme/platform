// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_http_native_origin.proto. Do not edit.

/// An absolute HTTPS origin with no credentials, query, fragment, or path state.
#[derive(Clone, Eq, PartialEq)]
pub struct HttpsOrigin(Url);

const _: fn(Url) -> Result<HttpsOrigin, HttpsTransportError> = HttpsOrigin::new;
