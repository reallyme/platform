// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Validated configuration derived from `RawExternalOriginPolicy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalOriginPolicyConfig {
    header_family: TrustedProxyHeaderFamily,
    trusted_forwarded_host: bool,
    trusted_forwarded_proto: bool,
    require_https_external_scheme: bool,
    strict_forwarded_header_consistency: bool,
    strip_raw_proxy_headers: bool,
}
