// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_http_worker_response_signatures.proto. Do not edit.

/// Builds only the HTTP response facilities required by the host adapter.
pub struct ResponseBuilder {
    headers: Headers,
    status: u16,
}

const _: fn(&Response) -> Headers = Response::headers;

const _: fn(&mut Response) -> Headers = Response::headers_mut;

const _: fn(&Response) -> u16 = Response::status_code;

const _: fn(Response) -> web_sys::Response = Response::into_web;

const _: fn() -> Result<ResponseBuilder> = ResponseBuilder::new;

const _: fn(ResponseBuilder, &str, &str) -> Result<ResponseBuilder> = ResponseBuilder::with_header;

const _: fn(ResponseBuilder, u16) -> ResponseBuilder = ResponseBuilder::with_status;

const _: fn(ResponseBuilder) -> Result<Response> = ResponseBuilder::empty;

const _: fn(ResponseBuilder, Vec<u8>) -> Result<Response> = ResponseBuilder::fixed;
