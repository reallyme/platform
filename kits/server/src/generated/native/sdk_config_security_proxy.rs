// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_security_proxy.proto. Do not edit.

/// Validated trusted proxy IP address or CIDR range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrustedProxyRange {
    network: IpAddr,
    prefix_len: u8,
}

/// Header family that an ingress must overwrite before forwarding requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustedProxyHeaderFamily {
    /// Standardized `Forwarded` header.
    Forwarded,
    /// `X-Forwarded-For`, `X-Forwarded-Host`, `X-Forwarded-Proto`, and port.
    XForwarded,
}

/// Trusted proxy header handling policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrustedProxyHeaders {
    /// Strip forwarded/proxy identity headers before app handlers observe the request.
    IgnoreAll,
    /// Trust forwarded/proxy identity headers only for configured peer ranges.
    ///
    /// This should only be used when the server process is reachable solely
    /// through a trusted ingress that overwrites these headers.
    TrustConfiguredProxies(Vec<TrustedProxyRange>),
}

/// Backward-compatible alias for trusted proxy metadata normalization posture.
pub type TrustedProxyRequestMetadataConfig = ExternalOriginPolicyConfig;

const _: fn() -> ExternalOriginPolicyConfig = ExternalOriginPolicyConfig::secure_defaults;

type ExternalOriginPolicyConfigNewSignature =
    fn(bool, bool, bool, bool, bool) -> ExternalOriginPolicyConfig;
const _: ExternalOriginPolicyConfigNewSignature = ExternalOriginPolicyConfig::new;

const _: fn(ExternalOriginPolicyConfig, TrustedProxyHeaderFamily) -> ExternalOriginPolicyConfig =
    ExternalOriginPolicyConfig::with_header_family;

const _: fn(ExternalOriginPolicyConfig) -> TrustedProxyHeaderFamily =
    ExternalOriginPolicyConfig::header_family;

const _: fn(ExternalOriginPolicyConfig) -> bool =
    ExternalOriginPolicyConfig::trusted_forwarded_host;

const _: fn(ExternalOriginPolicyConfig) -> bool =
    ExternalOriginPolicyConfig::trusted_forwarded_proto;

const _: fn(ExternalOriginPolicyConfig) -> bool =
    ExternalOriginPolicyConfig::require_https_external_scheme;

const _: fn(ExternalOriginPolicyConfig) -> bool =
    ExternalOriginPolicyConfig::strict_forwarded_header_consistency;

const _: fn(ExternalOriginPolicyConfig) -> bool =
    ExternalOriginPolicyConfig::strip_raw_proxy_headers;

const _: fn() -> TrustedProxyHeaders = TrustedProxyHeaders::ignore_all;

const _: fn(Vec<TrustedProxyRange>) -> Result<TrustedProxyHeaders, ConfigError> =
    TrustedProxyHeaders::trust_configured_proxies;

const _: fn(&TrustedProxyHeaders, Option<IpAddr>) -> bool = TrustedProxyHeaders::trusts_peer;

const _: fn(&str) -> Result<TrustedProxyRange, ConfigError> = TrustedProxyRange::parse;

const _: fn(TrustedProxyRange, IpAddr) -> bool = TrustedProxyRange::contains;
