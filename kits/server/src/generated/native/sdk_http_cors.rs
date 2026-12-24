// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_cors.proto. Do not edit.

const _: fn(&HttpServerConfig) -> Option<PreflightCorsLayer> = self::cors_layer;

const _: fn(&AppCorsConfig) -> Option<PreflightCorsLayer> = self::app_cors_layer;
