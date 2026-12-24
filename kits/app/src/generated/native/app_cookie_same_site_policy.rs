// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.AppCookieSameSitePolicy. Do not edit.

/// Validated same-site cookie transport policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppCookieSameSitePolicy {
    /// Restrict cookies to same-site requests only.
    Strict,
    /// Allow top-level cross-site navigations while blocking ambient use.
    Lax,
    /// Allow cross-site cookie transport. Requires `Secure`.
    None,
}
