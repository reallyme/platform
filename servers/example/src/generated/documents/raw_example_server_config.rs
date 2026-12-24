// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `RawExampleServerConfig`.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RawExampleServerConfig {
    /// Document member `application_profile`.
    application_profile: AppConfigProfile,
    /// Document member `bind_address`.
    bind_address: SocketAddr,
    /// Document member `request_timeout_seconds`.
    request_timeout_seconds: u64,
    /// Document member `request_body_limit_bytes`.
    request_body_limit_bytes: usize,
    /// Document member `metrics_idle_timeout_seconds`.
    metrics_idle_timeout_seconds: u64,
    /// Document member `shutdown_timeout_seconds`.
    shutdown_timeout_seconds: u64,
    /// Document member `connection_limits`.
    #[serde(default)]
    connection_limits: Option<RawConnectionLimits>,
    /// Document member `allowed_hosts`.
    #[serde(default)]
    allowed_hosts: Vec<String>,
    /// Document member `trusted_proxy_ranges`.
    #[serde(default)]
    trusted_proxy_ranges: Vec<String>,
    /// Document member `external_origin_policy`.
    #[serde(default)]
    external_origin_policy: Option<RawExternalOriginPolicy>,
}
