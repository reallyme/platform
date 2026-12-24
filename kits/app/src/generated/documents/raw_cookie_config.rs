// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `RawCookieConfig`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawCookieConfig {
    /// Document member `secure`.
    #[serde(default)]
    pub(super) secure: Option<bool>,
    /// Document member `domain`.
    #[serde(default)]
    pub(super) domain: Option<String>,
    /// Document member `same_site_policy`.
    #[serde(default)]
    pub(super) same_site_policy: Option<String>,
}
