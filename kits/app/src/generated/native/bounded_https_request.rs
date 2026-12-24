// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.BoundedHttpsRequest. Do not edit.

/// Validated native view of `BoundedHttpsRequest`.
pub struct BoundedHttpsRequest<'a> {
    /// Method.
    pub(super) method: Method,
    /// Target.
    pub(super) target: &'a str,
    /// Body.
    pub(super) body: &'a [u8],
    /// Timeout.
    pub(super) timeout: Duration,
    /// Limits.
    pub(super) limits: HttpsExchangeLimits,
    /// Content type.
    pub(super) content_type: Option<&'static str>,
    /// Accept.
    pub(super) accept: Option<&'static str>,
    /// Captured response header.
    pub(super) captured_response_header: Option<CapturedResponseHeader>,
}
