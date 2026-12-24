// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppHealthStatus. Do not edit.

/// App health contribution status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppHealthStatus",
    try_from = "crate::app_contract::AppHealthStatus"
)]
pub enum AppHealthStatus {
    /// App is ready from its own perspective.
    Ready,
    /// App is alive but should not receive traffic.
    NotReady,
    /// App health cannot be determined.
    Unknown,
}
