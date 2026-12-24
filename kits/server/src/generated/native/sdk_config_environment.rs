// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_environment.proto. Do not edit.

/// Validated environment variable name.
///
/// `reallyme-server-kit` intentionally validates the shape of variable names
/// but does not prescribe app-specific prefixes. Individual apps remain
/// responsible for choosing their own variable names and naming conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnvVarName(&'static str);

/// Deployment environment for a service instance.
///
/// This belongs in `reallyme-server-kit` because it describes runtime
/// deployment context rather than product semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceEnvironment {
    /// Local developer environment.
    Local,
    /// Shared development environment.
    Dev,
    /// Pre-production staging environment.
    Staging,
    /// Production environment.
    Prod,
}

/// Failure to parse a service deployment environment.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum ServiceEnvironmentParseError {
    /// The provided value does not match a supported environment token.
    #[error("service environment value is unsupported")]
    UnsupportedValue,
}

/// Describes whether a configuration value is optional, always required, or
/// required only in production-like environments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigCriticality {
    /// The value is optional in every environment.
    Optional,
    /// The value is required in every environment.
    Required,
    /// The value is optional in lower environments but required in staging and
    /// production. This is the fail-closed setting for production-critical
    /// configuration such as credentials or external service endpoints.
    RequiredInProduction,
}

const _: fn(&'static str) -> Result<EnvVarName, ConfigError> = EnvVarName::new;

const _: fn(EnvVarName) -> &'static str = EnvVarName::as_str;

const _: fn(ServiceEnvironment) -> bool = ServiceEnvironment::is_production_like;
