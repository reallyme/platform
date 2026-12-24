// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_http.proto. Do not edit.

/// Token-bucket policy parameters for one HTTP rate-limit tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpRateLimitTierPolicy {
    refill_tokens_per_second: u32,
    burst_tokens: u32,
    max_distinct_sources: usize,
    scope: HttpRateLimitScope,
    ipv6_source_prefix_len: u8,
}

/// Typed validation error for rate-limit tier policy construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid HTTP rate-limit tier policy: {reason:?}")]
pub struct HttpRateLimitTierPolicyError {
    reason: HttpRateLimitTierPolicyErrorReason,
}

/// Typed validation error for per-source IPv6 rate-limit grouping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid IPv6 rate-limit source prefix: {reason:?}")]
pub struct HttpIpv6SourcePrefixError {
    reason: HttpIpv6SourcePrefixErrorReason,
}

/// Distinct source-bucket scope for one rate-limit tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpRateLimitScope {
    /// Keep independent buckets for each derived request source.
    PerSource,
    /// Share one bucket across all request sources assigned to the tier.
    Shared,
}

/// Low-cardinality reason a rate-limit tier policy was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpRateLimitTierPolicyErrorReason {
    /// A bucket without refill permanently denies a source after its first burst.
    ZeroRefillTokens,
    /// A token bucket with no burst capacity can never admit traffic.
    ZeroBurstTokens,
    /// Per-source limiting requires at least one retained source bucket.
    ZeroMaxDistinctSources,
    /// Refilling more than the bucket can hold wastes work and obscures intent.
    RefillExceedsBurst,
}

/// Low-cardinality reason an IPv6 rate-limit source prefix was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpIpv6SourcePrefixErrorReason {
    /// Prefixes outside /48 through /128 either over-group clients or are invalid.
    OutsideSupportedRange,
}

const _: fn(HttpRateLimitTierPolicyError) -> HttpRateLimitTierPolicyErrorReason =
    HttpRateLimitTierPolicyError::reason;

const _: fn(HttpIpv6SourcePrefixError) -> HttpIpv6SourcePrefixErrorReason =
    HttpIpv6SourcePrefixError::reason;

const _: fn(u32, u32, usize) -> Result<HttpRateLimitTierPolicy, HttpRateLimitTierPolicyError> =
    HttpRateLimitTierPolicy::new;

const _: fn(HttpRateLimitTierPolicy, HttpRateLimitScope) -> HttpRateLimitTierPolicy =
    HttpRateLimitTierPolicy::with_scope;

const _: fn(
    HttpRateLimitTierPolicy,
    u8,
) -> Result<HttpRateLimitTierPolicy, HttpIpv6SourcePrefixError> =
    HttpRateLimitTierPolicy::with_ipv6_source_prefix_len;

const _: fn(HttpRateLimitTierPolicy) -> u32 = HttpRateLimitTierPolicy::refill_tokens_per_second;

const _: fn(HttpRateLimitTierPolicy) -> u32 = HttpRateLimitTierPolicy::burst_tokens;

const _: fn(HttpRateLimitTierPolicy) -> usize = HttpRateLimitTierPolicy::max_distinct_sources;

const _: fn(HttpRateLimitTierPolicy) -> HttpRateLimitScope = HttpRateLimitTierPolicy::scope;

const _: fn(HttpRateLimitTierPolicy) -> u8 = HttpRateLimitTierPolicy::ipv6_source_prefix_len;

const _: fn(HttpServerConfig, Router) -> HttpServerSpec = HttpServerSpec::new;

type HttpServerSpecWithListenerSignature =
    fn(HttpListenerName, HttpListenerVisibility, HttpServerConfig, Router) -> HttpServerSpec;
const _: HttpServerSpecWithListenerSignature = HttpServerSpec::with_listener;

const _: fn(HttpServerSpec, HttpRouteVisibilityPolicy) -> HttpServerSpec =
    HttpServerSpec::with_route_visibility_policy;

const _: fn(HttpServerSpec, Option<HttpRateLimitTierName>) -> HttpServerSpec =
    HttpServerSpec::with_rate_limit_tier;

type HttpServerSpecWithRateLimitPoliciesSignature = fn(
    HttpServerSpec,
    Arc<Vec<(HttpRateLimitTierName, HttpRateLimitTierPolicy)>>,
) -> HttpServerSpec;
const _: HttpServerSpecWithRateLimitPoliciesSignature = HttpServerSpec::with_rate_limit_policies;

const _: fn(&mut HttpServerSpec) -> RateLimitReader = HttpServerSpec::rate_limit_reader;

#[cfg(feature = "mtls")]
const _: fn(HttpServerSpec, super::ListenerMutualTls) -> HttpServerSpec =
    HttpServerSpec::with_mutual_tls;

#[cfg(feature = "http3")]
const _: fn(HttpServerSpec, super::ListenerServerTls) -> HttpServerSpec =
    HttpServerSpec::with_server_tls;
