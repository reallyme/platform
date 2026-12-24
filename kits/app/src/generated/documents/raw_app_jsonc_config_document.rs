// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `RawAppJsoncConfigDocument`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawAppJsoncConfigDocument<TCustom> {
    /// Document member `public_base_url`.
    #[serde(default)]
    pub(super) public_base_url: Option<String>,
    /// Document member `cors`.
    pub(super) cors: RawCorsConfig,
    /// Document member `cookies`.
    #[serde(default)]
    pub(super) cookies: Option<RawCookieConfig>,
    /// Document member `reflection_enabled`.
    pub(super) reflection_enabled: bool,
    /// Document member `downstream`.
    pub(super) downstream: BTreeMap<String, RawDownstreamEndpointConfig>,
    /// Document member `custom`.
    #[serde(flatten)]
    pub(super) custom: TCustom,
}
