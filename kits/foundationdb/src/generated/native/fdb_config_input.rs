// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.FdbConfigInput. Do not edit.

/// Validated native view of `FdbConfigInput`.
#[derive(Clone, PartialEq, Eq)]
pub struct FdbConfigInput {
    /// Fdb cluster file.
    pub fdb_cluster_file: Option<String>,
    /// Fdb api version.
    pub fdb_api_version: i32,
    /// Health check timeout millis.
    pub health_check_timeout_millis: u64,
}
