// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Validated configuration derived from `RawCookieConfig`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppCookieConfig {
    secure: bool,
    domain: Option<AppCookieDomain>,
    same_site_policy: AppCookieSameSitePolicy,
}
