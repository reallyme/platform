// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `AppServiceEndpointSourceDocument`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct AppServiceEndpointSourceDocument {
    /// Document member `base_url`.
    #[serde(default)]
    pub base_url: Option<String>,
    /// Document member `endpoints`.
    #[serde(default)]
    pub endpoints: Vec<String>,
    /// Document member `endpoint_selection`.
    #[serde(default)]
    pub endpoint_selection: Option<String>,
    /// Document member `locator`.
    #[serde(default)]
    pub locator: Option<AppServiceLocatorDocument>,
}
