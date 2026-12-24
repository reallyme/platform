// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppDependency. Do not edit.

/// Required dependency on another logical app.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppDependency",
    try_from = "crate::app_contract::AppDependency"
)]
pub struct AppDependency {
    app_name: AppName,
}
