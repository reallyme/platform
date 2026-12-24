// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `RawExternalOriginPolicy`.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RawExternalOriginPolicy {
    /// Document member `header_family`.
    header_family: RawTrustedProxyHeaderFamily,
    /// Document member `trusted_forwarded_host`.
    trusted_forwarded_host: bool,
    /// Document member `trusted_forwarded_proto`.
    trusted_forwarded_proto: bool,
    /// Document member `require_https_external_scheme`.
    require_https_external_scheme: bool,
    /// Document member `strict_forwarded_header_consistency`.
    strict_forwarded_header_consistency: bool,
    /// Document member `strip_raw_proxy_headers`.
    strip_raw_proxy_headers: bool,
}
