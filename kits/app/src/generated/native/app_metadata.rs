// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppMetadata. Do not edit.

/// Static metadata describing a logical app.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppMetadata",
    try_from = "crate::app_contract::AppMetadata"
)]
pub struct AppMetadata {
    name: AppName,
    version: AppVersion,
}
