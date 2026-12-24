// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_layers_normalize.proto. Do not edit.

/// Layer that normalizes transport-generated HTTP error responses into the
/// stable JSON public error envelope.
#[derive(Debug, Clone, Copy, Default)]
pub struct NormalizeHttpErrorResponsesLayer;

const _: fn() -> NormalizeHttpErrorResponsesLayer = self::normalize_http_error_responses_layer;
