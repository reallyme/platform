// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppConfigSource. Do not edit.

/// This is safe source metadata, never the configuration document or secret values.
/// Safe descriptor for where app config came from.
///
/// This type must never contain raw config bodies or secret values. It is only
/// for startup summaries and diagnostics such as `local.jsonc` or `env`.
#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppConfigSource",
    try_from = "crate::app_contract::AppConfigSource"
)]
pub struct AppConfigSource {
    format: AppConfigFormat,
    name: String,
}
