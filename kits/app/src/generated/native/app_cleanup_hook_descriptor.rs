// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppCleanupHookDescriptor. Do not edit.

/// Host-neutral descriptor for an app cleanup hook.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppCleanupHookDescriptor",
    try_from = "crate::app_contract::AppCleanupHookDescriptor"
)]
pub struct AppCleanupHookDescriptor {
    name: AppLifecycleName,
}
