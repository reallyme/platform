// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ValkeyConfigInput. Do not edit.

/// Validated native view of `ValkeyConfigInput`.
pub struct ValkeyConfigInput {
    /// Host.
    pub host: String,
    /// Port.
    pub port: u16,
    /// Database.
    pub database: u32,
    /// Username.
    pub username: Option<SecretString>,
    /// Password.
    pub password: Option<SecretString>,
    /// Key prefix.
    pub key_prefix: String,
    /// Transport security.
    pub transport_security: ValkeyTransportSecurity,
    /// Tls trust.
    pub tls_trust: ValkeyTlsTrust,
    /// Connection timeout millis.
    pub connection_timeout_millis: u64,
    /// Response timeout millis.
    pub response_timeout_millis: u64,
    /// Retry attempts.
    pub retry_attempts: u32,
    /// Concurrency limit.
    pub concurrency_limit: u32,
    /// Pipeline buffer size.
    pub pipeline_buffer_size: u32,
}
