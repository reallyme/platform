// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_http_worker_fetch.proto. Do not edit.

/// A fetch response with a thirty-second whole-exchange deadline.
pub struct FetchResponse {
    inner: web_sys::Response,
    deadline: Deadline,
    _abort: AbortOnDrop,
}

const _: fn(&FetchResponse) -> u16 = FetchResponse::status_code;

const _: fn(&FetchResponse) -> Headers = FetchResponse::headers;
