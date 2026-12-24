// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/postgres_sdk_connector.proto. Do not edit.

/// Low-cardinality PostgreSQL pool health snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostgresHealthReport {
    /// Total connections currently owned by the pool.
    pub connections: u32,
    /// Connections currently idle and immediately available.
    pub idle_connections: u32,
    /// Whether certificate-validated TLS is active.
    pub tls_enabled: bool,
}
