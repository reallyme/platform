// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_config_document_cookies.proto. Do not edit.

/// Validated cookie domain attribute value.
#[derive(Clone, PartialEq, Eq)]
pub struct AppCookieDomain(String);

const _: fn(&AppCookieConfig) -> bool = AppCookieConfig::secure;

const _: fn(&AppCookieConfig) -> Option<&AppCookieDomain> = AppCookieConfig::domain;

const _: fn(&AppCookieConfig) -> AppCookieSameSitePolicy = AppCookieConfig::same_site_policy;

const _: fn(&AppCookieDomain) -> &str = AppCookieDomain::as_str;
