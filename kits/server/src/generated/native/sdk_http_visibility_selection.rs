// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_visibility_selection.proto. Do not edit.

/// How a route visibility rule matches a request target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpRouteMatchKind {
    /// Match the exact request path or RPC method path.
    Exact,
    /// Match this path and any child path below it.
    Prefix,
}
