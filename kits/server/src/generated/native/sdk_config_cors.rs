// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_cors.proto. Do not edit.

/// Shared CORS policy configuration.
///
/// This type only models generic transport policy. Service-specific route or
/// product authorization policy must not be encoded here.
#[derive(Clone, PartialEq, Eq)]
pub struct CorsConfig(CorsPolicy);

/// Validated collection of exact CORS origins.
#[derive(Clone, PartialEq, Eq)]
pub struct ExactCorsOrigins {
    origins: Vec<ExactCorsOrigin>,
}

/// Validated exact CORS origin.
///
/// The value is not a secret, but `Debug` remains conservative so startup and
/// config-derived logs do not blindly echo arbitrary configuration values.
#[derive(Clone, PartialEq, Eq)]
pub struct ExactCorsOrigin {
    raw: String,
    header_value: HeaderValue,
}

const _: fn() -> CorsConfig = CorsConfig::no_cors;

const _: fn(&str) -> Result<CorsConfig, ConfigError> = CorsConfig::allow_exact_origin;

const _: fn(Vec<String>) -> Result<CorsConfig, ConfigError> = CorsConfig::allow_exact_origins;

const _: fn(ServiceEnvironment) -> Result<CorsConfig, ConfigError> =
    CorsConfig::allow_any_for_development_only;

const _: fn(&CorsConfig) -> bool = CorsConfig::is_disabled;

const _: fn(&CorsConfig) -> Option<&ExactCorsOrigins> = CorsConfig::exact_origins;

const _: fn(&CorsConfig) -> bool = CorsConfig::allows_any_origin;

const _: fn(Vec<ExactCorsOrigin>) -> Result<ExactCorsOrigins, ConfigError> = ExactCorsOrigins::new;

const _: fn(&ExactCorsOrigins) -> &[ExactCorsOrigin] = ExactCorsOrigins::as_slice;

const _: fn(&str) -> Result<ExactCorsOrigin, ConfigError> = ExactCorsOrigin::new;

const _: fn(&ExactCorsOrigin) -> &HeaderValue = ExactCorsOrigin::as_header_value;

const _: fn(&ExactCorsOrigin) -> &str = ExactCorsOrigin::as_str;
