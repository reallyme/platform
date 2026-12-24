// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_testing_response_signatures.proto. Do not edit.

const _: fn(&TestResponse) -> StatusCode = TestResponse::status_code;

const _: fn(&TestResponse) -> &HeaderMap = TestResponse::headers;

const _: fn(&TestResponse) -> &Bytes = TestResponse::as_bytes;

const _: fn(&TestResponse) -> Result<&str, TestHttpErrorReason> = TestResponse::text;
