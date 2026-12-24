// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_layers_timeout.proto. Do not edit.

/// Layer that enforces a stable request timeout.
#[derive(Debug, Clone, Copy)]
pub struct HttpTimeoutLayer {
    request_timeout: Duration,
}

const _: fn(&HttpServerConfig) -> HttpTimeoutLayer = self::timeout_layer;
