// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/foundationdb_sdk_fdb_connector.proto. Do not edit.

/// Low-cardinality FoundationDB health snapshot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FdbHealthReport {
    /// Runtime API behavior selected when the process initialized FoundationDB.
    pub api_version: i32,
    /// Cluster read version observed by the readiness transaction.
    pub read_version: i64,
    /// Client network-thread saturation, when supported by the runtime API.
    pub main_thread_busyness: Option<f64>,
}

/// Backwards-compatible name for [`FoundationDbConnector`].
pub type FdbContext = FoundationDbConnector;
