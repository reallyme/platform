// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_http_native_client.proto. Do not edit.

const _: fn(HttpsOrigin) -> Result<BoundedHttpsClient, HttpsTransportError> =
    BoundedHttpsClient::new;

const _: fn(HttpsOrigin, rustls::RootCertStore) -> Result<BoundedHttpsClient, HttpsTransportError> =
    BoundedHttpsClient::new_with_custom_tls_roots;
