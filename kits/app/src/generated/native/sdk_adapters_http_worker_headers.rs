// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_http_worker_headers.proto. Do not edit.

/// A Web Headers handle; values are never included in adapter errors or Debug output.
pub struct Headers(pub(super) web_sys::Headers);

const _: fn() -> Result<Headers> = Headers::new;

const _: fn(&Headers, &str) -> Result<Option<String>> = Headers::get;

type HeadersSetSignature = fn(&Headers, &str, &str) -> Result<()>;
const _: HeadersSetSignature = Headers::set;

const _: fn(Headers) -> web_sys::Headers = Headers::into_web;
