// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppStartupCheckDescriptor. Do not edit.

/// Host-neutral descriptor for an app startup check.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppStartupCheckDescriptor",
    try_from = "crate::app_contract::AppStartupCheckDescriptor"
)]
pub struct AppStartupCheckDescriptor {
    name: AppLifecycleName,
}
