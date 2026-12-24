// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppHealthContribution. Do not edit.

/// Host-neutral app health contribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppHealthContribution",
    try_from = "crate::app_contract::AppHealthContribution"
)]
pub struct AppHealthContribution {
    status: AppHealthStatus,
}
