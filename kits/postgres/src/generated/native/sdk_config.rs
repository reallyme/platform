// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/postgres_sdk_config.proto. Do not edit.

/// Validated PostgreSQL configuration.
pub struct PostgresConfig {
    connection_uri: SecretString,
    application_name: Option<String>,
    max_pool_size: u32,
    min_pool_size: u32,
    connection_timeout: Duration,
    transport_security: PostgresTransportSecurity,
    tls_trust: PostgresTlsTrust,
    statement_timeout_millis: u64,
    lock_timeout_millis: u64,
    idle_transaction_timeout_millis: u64,
}

/// PostgreSQL transport-security policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostgresTransportSecurity {
    /// Require certificate-validated TLS. This is the production default.
    RequireTls,
    /// Permit plaintext only for explicitly configured local development.
    AllowPlaintextForDevelopment,
}

/// Certificate roots trusted by PostgreSQL TLS connections.
#[derive(Clone, PartialEq, Eq)]
pub enum PostgresTlsTrust {
    /// Use operating-system roots, or bundled public roots if none are usable.
    NativeRoots,
    /// Trust only certificates chaining to this private CA PEM file.
    CustomRootCertificate(PathBuf),
}

const _: fn(PostgresConfigInput) -> PostgresResult<PostgresConfig> = PostgresConfig::new;

const _: fn(&str) -> PostgresResult<PostgresConfig> = PostgresConfig::from_env_prefix;

const _: fn(&PostgresConfig) -> Option<&str> = PostgresConfig::application_name;

const _: fn(&PostgresConfig) -> u32 = PostgresConfig::max_pool_size;

const _: fn(&PostgresConfig) -> u32 = PostgresConfig::min_pool_size;

const _: fn(&PostgresConfig) -> Duration = PostgresConfig::connection_timeout;

const _: fn(&PostgresConfig) -> PostgresTransportSecurity = PostgresConfig::transport_security;

const _: fn(&PostgresConfig) -> &PostgresTlsTrust = PostgresConfig::tls_trust;
