// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppBackgroundTaskDescriptor. Do not edit.

/// Host-neutral descriptor for an app background task.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppBackgroundTaskDescriptor",
    try_from = "crate::app_contract::AppBackgroundTaskDescriptor"
)]
pub struct AppBackgroundTaskDescriptor {
    name: AppLifecycleName,
}
