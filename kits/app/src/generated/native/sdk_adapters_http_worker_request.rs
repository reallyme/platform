// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_http_worker_request.proto. Do not edit.

/// An incoming Web request with a validated path and no application-domain state.
pub struct Request {
    inner: web_sys::Request,
    path: String,
    method: Method,
}

/// Methods distinguished by the Worker host's route policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// HTTP GET.
    Get,
    /// HTTP POST.
    Post,
    /// HTTP OPTIONS.
    Options,
    /// Another method, which the application route policy must reject or handle.
    Other,
}

const _: fn(web_sys::Request) -> Result<Request> = Request::from_web;

const _: fn(&Request) -> &str = Request::path;

const _: fn(&Request) -> Method = Request::method;

const _: fn(&Request) -> Headers = Request::headers;
