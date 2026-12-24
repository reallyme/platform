// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `AppServiceLocatorDocument`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct AppServiceLocatorDocument {
    /// Document member `mode`.
    pub mode: String,
    /// Document member `service`.
    pub service: String,
    /// Document member `tags`.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Document member `port`.
    #[serde(default)]
    pub port: Option<u16>,
    /// Document member `scheme`.
    #[serde(default)]
    pub scheme: Option<String>,
}
