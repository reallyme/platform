// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppConfigFormat. Do not edit.

/// App config source format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppConfigFormat",
    try_from = "crate::app_contract::AppConfigFormat"
)]
pub enum AppConfigFormat {
    /// JSON with comments.
    Jsonc,
    /// Environment variables.
    Environment,
    /// Host-provided structured config object.
    HostObject,
}
