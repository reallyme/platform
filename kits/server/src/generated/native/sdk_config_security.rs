// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_security.proto. Do not edit.

/// HTTP security response-header policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecurityHeadersConfig {
    enabled: bool,
}

/// Validated maximum HTTP header count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpHeaderCountLimit(usize);

/// Validated aggregate HTTP header byte limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpHeaderBytesLimit(usize);

/// Validated HTTP header admission limits.
///
/// The native server runtime applies these before app handlers run. This is a
/// transport-level slowloris/header-bloat guard, not a product abuse policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpHeaderLimitConfig {
    max_header_count: HttpHeaderCountLimit,
    max_header_bytes: HttpHeaderBytesLimit,
}

/// Validated host or HTTP/2 `:authority` value.
#[derive(Clone, PartialEq, Eq)]
pub struct HostAuthority {
    normalized: String,
    host: String,
    port: Option<NetworkPort>,
}

/// Validated HTTP security posture for a server process.
///
/// This config is intentionally generic and transport-focused. Product
/// authentication, authorization, tenancy, and business abuse policy belong in
/// app crates. Server-kit owns this layer because it protects every route
/// before app behavior runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpSecurityConfig {
    security_headers: SecurityHeadersConfig,
    host_authority_policy: HostAuthorityPolicy,
    trusted_proxy_headers: TrustedProxyHeaders,
    external_origin_policy: ExternalOriginPolicyConfig,
    operational_route_access: OperationalRouteAccess,
    header_limits: HttpHeaderLimitConfig,
}

/// Host/authority allowlist policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostAuthorityPolicy {
    /// Any syntactically valid host is allowed.
    ///
    /// This is the compatibility default because some deployments sit behind
    /// gateways that rewrite host/authority. Public deployments should prefer
    /// [`Self::allow_list`] once their ingress hostnames are known.
    Any,
    /// Only the configured authorities are allowed.
    AllowList(Vec<HostAuthority>),
}

/// Exposure policy for runtime-owned operational HTTP routes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationalRouteAccess {
    /// Operational routes are reachable only from loopback clients.
    LocalOnly,
    /// Operational routes are reachable from any client.
    ///
    /// This is useful behind trusted gateways that enforce their own access
    /// control, but it should be an explicit deployment choice.
    Public,
}

type HttpSecurityConfigNewSignature = fn(
    SecurityHeadersConfig,
    HostAuthorityPolicy,
    TrustedProxyHeaders,
    ExternalOriginPolicyConfig,
    OperationalRouteAccess,
) -> HttpSecurityConfig;
const _: HttpSecurityConfigNewSignature = HttpSecurityConfig::new;

const _: fn() -> HttpSecurityConfig = HttpSecurityConfig::secure_defaults;

const _: fn(HttpSecurityConfig, HttpHeaderLimitConfig) -> HttpSecurityConfig =
    HttpSecurityConfig::with_header_limits;

const _: fn(&HttpSecurityConfig) -> SecurityHeadersConfig = HttpSecurityConfig::security_headers;

const _: fn(&HttpSecurityConfig) -> &HostAuthorityPolicy =
    HttpSecurityConfig::host_authority_policy;

const _: fn(&HttpSecurityConfig) -> &TrustedProxyHeaders =
    HttpSecurityConfig::trusted_proxy_headers;

const _: fn(&HttpSecurityConfig) -> ExternalOriginPolicyConfig =
    HttpSecurityConfig::external_origin_policy;

const _: fn(&HttpSecurityConfig) -> TrustedProxyRequestMetadataConfig =
    HttpSecurityConfig::trusted_proxy_request_metadata;

const _: fn(&HttpSecurityConfig) -> OperationalRouteAccess =
    HttpSecurityConfig::operational_route_access;

const _: fn(&HttpSecurityConfig) -> HttpHeaderLimitConfig = HttpSecurityConfig::header_limits;

const _: fn() -> SecurityHeadersConfig = SecurityHeadersConfig::secure_defaults;

const _: fn() -> SecurityHeadersConfig = SecurityHeadersConfig::disabled;

const _: fn(SecurityHeadersConfig) -> bool = SecurityHeadersConfig::enabled;

const _: fn(HttpHeaderCountLimit, HttpHeaderBytesLimit) -> HttpHeaderLimitConfig =
    HttpHeaderLimitConfig::new;

const _: fn() -> HttpHeaderLimitConfig = HttpHeaderLimitConfig::secure_defaults;

const _: fn(HttpHeaderLimitConfig) -> HttpHeaderCountLimit =
    HttpHeaderLimitConfig::max_header_count;

const _: fn(HttpHeaderLimitConfig) -> HttpHeaderBytesLimit =
    HttpHeaderLimitConfig::max_header_bytes;

const _: fn(usize) -> Result<HttpHeaderCountLimit, ConfigError> = HttpHeaderCountLimit::new;

const _: fn(HttpHeaderCountLimit) -> usize = HttpHeaderCountLimit::as_usize;

const _: fn(usize) -> Result<HttpHeaderBytesLimit, ConfigError> = HttpHeaderBytesLimit::new;

const _: fn(HttpHeaderBytesLimit) -> usize = HttpHeaderBytesLimit::as_usize;

type HostAuthorityValidateAuthoritySignature = fn(&str) -> Result<(), ConfigError>;
const _: HostAuthorityValidateAuthoritySignature = HostAuthority::validate_authority;

const _: fn(&HostAuthority) -> &str = HostAuthority::as_str;

const _: fn(&HostAuthority) -> &str = HostAuthority::host;

const _: fn(&HostAuthority) -> Option<NetworkPort> = HostAuthority::port;

const _: fn(&HostAuthority) -> bool = HostAuthority::has_explicit_port;

const _: fn() -> HostAuthorityPolicy = HostAuthorityPolicy::allow_any;

const _: fn(Vec<HostAuthority>) -> Result<HostAuthorityPolicy, ConfigError> =
    HostAuthorityPolicy::allow_list;

const _: fn(&HostAuthorityPolicy, &str) -> bool = HostAuthorityPolicy::allows;

const _: fn(&HostAuthorityPolicy, &HostAuthority) -> bool = HostAuthorityPolicy::allows_normalized;

const _: fn() -> OperationalRouteAccess = OperationalRouteAccess::local_only;

/// Default maximum number of HTTP headers accepted before app handlers run.
pub const DEFAULT_HTTP_HEADER_COUNT_LIMIT_VALUE: usize = 100;

/// Default aggregate HTTP header name/value byte budget.
pub const DEFAULT_HTTP_HEADER_BYTES_LIMIT_VALUE: usize = 65536;

/// Platform maximum HTTP header count.
pub const MAX_HTTP_HEADER_COUNT_LIMIT_VALUE: usize = 256;

/// Platform maximum aggregate HTTP header name/value byte budget.
pub const MAX_HTTP_HEADER_BYTES_LIMIT_VALUE: usize = 262144;

/// Default validated HTTP header-count limit.
pub const DEFAULT_HTTP_HEADER_COUNT_LIMIT: HttpHeaderCountLimit = {
    assert!(
        DEFAULT_HTTP_HEADER_COUNT_LIMIT_VALUE > 0
            && DEFAULT_HTTP_HEADER_COUNT_LIMIT_VALUE <= MAX_HTTP_HEADER_COUNT_LIMIT_VALUE
    );
    HttpHeaderCountLimit(DEFAULT_HTTP_HEADER_COUNT_LIMIT_VALUE)
};

/// Default validated aggregate HTTP header byte limit.
pub const DEFAULT_HTTP_HEADER_BYTES_LIMIT: HttpHeaderBytesLimit = {
    assert!(
        DEFAULT_HTTP_HEADER_BYTES_LIMIT_VALUE > 0
            && DEFAULT_HTTP_HEADER_BYTES_LIMIT_VALUE <= MAX_HTTP_HEADER_BYTES_LIMIT_VALUE
    );
    HttpHeaderBytesLimit(DEFAULT_HTTP_HEADER_BYTES_LIMIT_VALUE)
};
