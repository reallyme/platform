// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_http_native_response.proto. Do not edit.

const _: fn(&BoundedHttpsResponse) -> u16 = BoundedHttpsResponse::status_code;

const _: fn(&BoundedHttpsResponse) -> Option<&[u8]> = BoundedHttpsResponse::content_type;

const _: fn(&BoundedHttpsResponse) -> Option<&[u8]> = BoundedHttpsResponse::captured_header;

const _: fn(&BoundedHttpsResponse) -> &[u8] = BoundedHttpsResponse::body;
