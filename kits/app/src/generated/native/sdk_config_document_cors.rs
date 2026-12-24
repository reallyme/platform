// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_config_document_cors.proto. Do not edit.

/// Standard app CORS config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppCorsConfig {
    allowed_origins: Vec<AppBaseUrl>,
}

const _: fn(&AppCorsConfig) -> &[AppBaseUrl] = AppCorsConfig::allowed_origins;

const _: fn(&AppCorsConfig) -> bool = AppCorsConfig::is_enabled;
