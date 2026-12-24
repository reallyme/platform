// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Validated configuration derived from `RawAppJsoncConfigDocument`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppJsoncConfigDocument<TCustom> {
    public_base_url: Option<AppBaseUrl>,
    cors: AppCorsConfig,
    cookies: Option<AppCookieConfig>,
    reflection_enabled: bool,
    downstream: AppDownstreamConfig,
    custom: TCustom,
}
impl<TCustom> AppJsoncConfigDocument<TCustom> {
    /// Returns the optional public base URL.
    pub const fn public_base_url(&self) -> Option<&AppBaseUrl> {
        self.public_base_url.as_ref()
    }
    /// Returns CORS config.
    pub const fn cors(&self) -> &AppCorsConfig {
        &self.cors
    }
    /// Returns optional cookie/session transport config.
    pub const fn cookies(&self) -> Option<&AppCookieConfig> {
        self.cookies.as_ref()
    }
    /// Returns whether reflection is requested.
    pub const fn reflection_enabled(&self) -> bool {
        self.reflection_enabled
    }
    /// Returns downstream endpoint config.
    pub const fn downstream(&self) -> &AppDownstreamConfig {
        &self.downstream
    }
    /// Returns app-specific custom config.
    pub const fn custom(&self) -> &TCustom {
        &self.custom
    }
}
