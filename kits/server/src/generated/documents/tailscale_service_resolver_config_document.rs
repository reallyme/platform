// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `TailscaleServiceResolverConfigDocument`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TailscaleServiceResolverConfigDocument {
    /// Document member `dns_suffix`.
    #[serde(default)]
    pub dns_suffix: Option<String>,
    /// Document member `default_scheme`.
    #[serde(default)]
    pub default_scheme: Option<String>,
    /// Document member `default_port`.
    #[serde(default)]
    pub default_port: Option<u16>,
}
