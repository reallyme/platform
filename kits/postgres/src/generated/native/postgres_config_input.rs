// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.PostgresConfigInput. Do not edit.

/// Validated native view of `PostgresConfigInput`.
pub struct PostgresConfigInput {
    /// Connection uri.
    pub connection_uri: SecretString,
    /// Application name.
    pub application_name: Option<String>,
    /// Max pool size.
    pub max_pool_size: u32,
    /// Min pool size.
    pub min_pool_size: u32,
    /// Connection timeout millis.
    pub connection_timeout_millis: u64,
    /// Transport security.
    pub transport_security: PostgresTransportSecurity,
    /// Tls trust.
    pub tls_trust: PostgresTlsTrust,
    /// Statement timeout millis.
    pub statement_timeout_millis: u64,
    /// Lock timeout millis.
    pub lock_timeout_millis: u64,
    /// Idle transaction timeout millis.
    pub idle_transaction_timeout_millis: u64,
}
