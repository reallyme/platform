// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_env.proto. Do not edit.

/// Real process environment provider.
#[derive(Debug, Default, Clone, Copy)]
pub struct ProcessEnvironment;

/// Abstraction over a source of environment values.
///
/// Service-specific configuration types own their variable names and loading
/// policy. This trait allows them to remain testable without coupling unit
/// tests to process-global environment mutation.
///
/// This is a startup-time configuration boundary, not a runtime shared-state
/// service trait. It intentionally does not require `Send + Sync`; callers that
/// need to share an environment provider can wrap a concrete provider in their
/// own startup code without widening the server-kit API.
pub trait EnvironmentProvider {
    /// Returns the raw environment value if present.
    fn get(&self, name: EnvVarName) -> Result<Option<String>, ConfigError>;
}

/// Implemented by app-specific configuration types that load themselves
/// from an environment provider.
///
/// Implementations are expected to map parse and validation failures into
/// documented `ConfigError` variants without echoing raw environment values.
/// This keeps the public error surface stable and safe for startup logs while
/// still allowing services to classify failures with typed reasons.
pub trait FromEnvironment: Sized {
    /// Constructs the configuration object from the provided environment source.
    fn from_environment<E>(environment: &E) -> Result<Self, ConfigError>
    where
        E: EnvironmentProvider;
}

/// Implemented by configuration types that perform explicit post-load
/// validation or cross-field checks.
pub trait ValidateConfig: Sized {
    /// Validates the configuration and returns the validated value.
    fn validate(self) -> Result<Self, ConfigError>;
}
