// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_http_conventions.proto. Do not edit.

/// Host-neutral policy surface for app-owned HTTP adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpAdapterConventions;

impl HttpAdapterConventions {
    /// App adapters should not install process middleware.
    pub const APP_INSTALLS_PROCESS_MIDDLEWARE: bool = false;

    /// HTTP/JSON is not canonical when an RPC contract exists.
    pub const HTTP_JSON_IS_CANONICAL: bool = false;
}
