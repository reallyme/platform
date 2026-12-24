// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Validated configuration derived from `TailscaleServiceResolverConfigDocument`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TailscaleServiceResolverConfig {
    dns_suffix: String,
    default_scheme: AppServiceEndpointScheme,
    default_port: u16,
}
