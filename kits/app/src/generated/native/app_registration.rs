// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppRegistration. Do not edit.

/// Host-neutral app registration descriptor.
///
/// This type describes what an app is and what other apps it requires. It does
/// not register routes, bind listeners, or start work; concrete hosts decide
/// how to adapt the descriptor into their runtime model.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppRegistration",
    try_from = "crate::app_contract::AppRegistration"
)]
pub struct AppRegistration {
    metadata: AppMetadata,
    dependencies: Vec<AppDependency>,
}
