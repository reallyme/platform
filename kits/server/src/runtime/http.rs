// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use axum::Router;
use axum::body::Body;
use axum::http::Request;
use std::sync::Arc;
use thiserror::Error;

use crate::config::HttpServerConfig;
use crate::http::response_admission::BeginHttpResponseAdmission;
use crate::http::{
    HttpListenerName, HttpListenerVisibility, HttpRateLimitTierName, HttpResponseAdmission,
    HttpRouteVisibilityPolicy,
};
use crate::runtime::{RateLimitReader, RateLimitRegistry};

#[path = "http/serve.rs"]
mod serve;

pub(crate) use serve::{HttpServePolicy, serve_http};

pub(crate) type ResponseMapper =
    Arc<dyn Fn(&str, axum::response::Response) -> axum::response::Response + Send + Sync>;

/// HTTP server input owned by server composition and run by [`crate::runtime::ServerRuntime`].
pub struct HttpServerSpec {
    #[cfg(feature = "mtls")]
    tls: Option<super::mutual_tls::ListenerTls>,
    name: HttpListenerName,
    visibility: HttpListenerVisibility,
    config: HttpServerConfig,
    app_router: Router,
    response_mapper: Option<ResponseMapper>,
    response_admission: Option<BeginHttpResponseAdmission>,
    route_visibility_policy: HttpRouteVisibilityPolicy,
    rate_limit_tier: Option<HttpRateLimitTierName>,
    rate_limit_policies: Arc<Vec<(HttpRateLimitTierName, HttpRateLimitTierPolicy)>>,
    rate_limit_reader: Option<RateLimitReader>,
}

/// Distinct source-bucket scope for one rate-limit tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpRateLimitScope {
    /// Keep independent buckets for each derived request source.
    PerSource,
    /// Share one bucket across all request sources assigned to the tier.
    Shared,
}

/// Token-bucket policy parameters for one HTTP rate-limit tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpRateLimitTierPolicy {
    refill_tokens_per_second: u32,
    burst_tokens: u32,
    max_distinct_sources: usize,
    scope: HttpRateLimitScope,
    ipv6_source_prefix_len: u8,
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

/// Typed validation error for rate-limit tier policy construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid HTTP rate-limit tier policy: {reason:?}")]
pub struct HttpRateLimitTierPolicyError {
    reason: HttpRateLimitTierPolicyErrorReason,
}

impl HttpRateLimitTierPolicyError {
    const fn new(reason: HttpRateLimitTierPolicyErrorReason) -> Self {
        Self { reason }
    }

    /// Returns the low-cardinality rejection reason.
    pub const fn reason(self) -> HttpRateLimitTierPolicyErrorReason {
        self.reason
    }
}

/// Low-cardinality reason an IPv6 rate-limit source prefix was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpIpv6SourcePrefixErrorReason {
    /// Prefixes outside /48 through /128 either over-group clients or are invalid.
    OutsideSupportedRange,
}

/// Typed validation error for per-source IPv6 rate-limit grouping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid IPv6 rate-limit source prefix: {reason:?}")]
pub struct HttpIpv6SourcePrefixError {
    reason: HttpIpv6SourcePrefixErrorReason,
}

impl HttpIpv6SourcePrefixError {
    /// Returns the low-cardinality rejection reason.
    pub const fn reason(self) -> HttpIpv6SourcePrefixErrorReason {
        self.reason
    }
}

impl HttpRateLimitTierPolicy {
    /// Constructs a tier policy.
    pub fn new(
        refill_tokens_per_second: u32,
        burst_tokens: u32,
        max_distinct_sources: usize,
    ) -> Result<Self, HttpRateLimitTierPolicyError> {
        if refill_tokens_per_second == 0 {
            return Err(HttpRateLimitTierPolicyError::new(
                HttpRateLimitTierPolicyErrorReason::ZeroRefillTokens,
            ));
        }
        if burst_tokens == 0 {
            return Err(HttpRateLimitTierPolicyError::new(
                HttpRateLimitTierPolicyErrorReason::ZeroBurstTokens,
            ));
        }
        if max_distinct_sources == 0 {
            return Err(HttpRateLimitTierPolicyError::new(
                HttpRateLimitTierPolicyErrorReason::ZeroMaxDistinctSources,
            ));
        }
        if refill_tokens_per_second > burst_tokens {
            return Err(HttpRateLimitTierPolicyError::new(
                HttpRateLimitTierPolicyErrorReason::RefillExceedsBurst,
            ));
        }

        Ok(Self {
            refill_tokens_per_second,
            burst_tokens,
            max_distinct_sources,
            scope: HttpRateLimitScope::PerSource,
            ipv6_source_prefix_len: 64,
        })
    }

    /// Returns a copy of this policy with explicit bucket scope.
    pub const fn with_scope(mut self, scope: HttpRateLimitScope) -> Self {
        self.scope = scope;
        self
    }

    /// Sets the IPv6 network prefix used to group per-source request buckets.
    pub fn with_ipv6_source_prefix_len(
        mut self,
        prefix_len: u8,
    ) -> Result<Self, HttpIpv6SourcePrefixError> {
        if !(48..=128).contains(&prefix_len) {
            return Err(HttpIpv6SourcePrefixError {
                reason: HttpIpv6SourcePrefixErrorReason::OutsideSupportedRange,
            });
        }
        self.ipv6_source_prefix_len = prefix_len;
        Ok(self)
    }

    /// Returns how many tokens the bucket refills each second.
    pub const fn refill_tokens_per_second(self) -> u32 {
        self.refill_tokens_per_second
    }

    /// Returns the maximum burst token capacity.
    pub const fn burst_tokens(self) -> u32 {
        self.burst_tokens
    }

    /// Returns the maximum number of distinct source buckets retained.
    pub const fn max_distinct_sources(self) -> usize {
        self.max_distinct_sources
    }

    /// Returns whether the tier keeps per-source or shared buckets.
    pub const fn scope(self) -> HttpRateLimitScope {
        self.scope
    }

    /// Returns the IPv6 prefix used for per-source request bucket identity.
    pub const fn ipv6_source_prefix_len(self) -> u8 {
        self.ipv6_source_prefix_len
    }
}

impl HttpServerSpec {
    /// Require mutually authenticated TLS and expose the verified client
    /// leaf as a typed request extension on this listener only.
    #[cfg(feature = "mtls")]
    #[must_use]
    pub fn with_mutual_tls(mut self, tls: super::ListenerMutualTls) -> Self {
        self.tls = Some(tls.into());
        self
    }

    /// Enable HTTPS without requiring client certificates. An explicit
    /// mutual TLS policy takes precedence regardless of builder order.
    #[cfg(feature = "http3")]
    #[must_use]
    pub fn with_server_tls(mut self, tls: super::ListenerServerTls) -> Self {
        if !self
            .tls
            .as_ref()
            .is_some_and(|settings| settings.require_client)
        {
            self.tls = Some(tls.0);
        }
        self
    }

    /// Creates an HTTP server spec from validated config and app/server-owned routes.
    pub fn new(config: HttpServerConfig, app_router: Router) -> Self {
        Self {
            name: HttpListenerName::http_default(),
            visibility: HttpListenerVisibility::Public,
            config,
            app_router,
            response_mapper: None,
            response_admission: None,
            route_visibility_policy: HttpRouteVisibilityPolicy::allow_all(),
            rate_limit_tier: None,
            rate_limit_policies: Arc::new(Vec::new()),
            #[cfg(feature = "mtls")]
            tls: None,
            rate_limit_reader: None,
        }
    }

    /// Creates an HTTP server spec for a named listener.
    pub fn with_listener(
        name: HttpListenerName,
        visibility: HttpListenerVisibility,
        config: HttpServerConfig,
        app_router: Router,
    ) -> Self {
        Self {
            name,
            visibility,
            ..Self::new(config, app_router)
        }
    }

    /// Maps completed responses after every listener guard and transport layer.
    ///
    /// Protocol owners can preserve their wire error contract for failures raised
    /// before application dispatch. The listener retains the status and existing
    /// non-representation headers. The mapper returns the protocol's body and
    /// representation headers, including the content type.
    pub fn with_response_mapper<F>(mut self, mapper: F) -> Self
    where
        F: Fn(&str, axum::response::Response) -> axum::response::Response + Send + Sync + 'static,
    {
        self.response_mapper = Some(Arc::new(mapper));
        self
    }

    /// Registers terminal response admission for selected native HTTP POST requests.
    /// Registration runs before dispatch. The matching job runs after listener
    /// policy and response mapping, just before the response is handed to Hyper.
    /// Registration must not block. Saturated listeners skip it, leaving routes
    /// to return their ordinary response without a guarded writer.
    pub fn with_response_admission(
        mut self,
        begin: impl Fn(&mut Request<Body>) -> Option<HttpResponseAdmission> + Send + Sync + 'static,
    ) -> Self {
        self.response_admission = Some(Arc::new(begin));
        self
    }

    pub(crate) fn response_admission(&self) -> Option<BeginHttpResponseAdmission> {
        self.response_admission.as_ref().map(Arc::clone)
    }

    pub(crate) fn response_mapper(&self) -> Option<ResponseMapper> {
        self.response_mapper.as_ref().map(Arc::clone)
    }

    /// Attaches route visibility policy evaluated before app handlers run.
    pub fn with_route_visibility_policy(mut self, policy: HttpRouteVisibilityPolicy) -> Self {
        self.route_visibility_policy = policy;
        self
    }

    /// Attaches an optional listener-level rate-limit tier name.
    pub fn with_rate_limit_tier(mut self, rate_limit_tier: Option<HttpRateLimitTierName>) -> Self {
        self.rate_limit_tier = rate_limit_tier;
        self
    }

    /// Attaches named token-bucket rate-limit policies for route-level tiers.
    pub fn with_rate_limit_policies(
        mut self,
        rate_limit_policies: Arc<Vec<(HttpRateLimitTierName, HttpRateLimitTierPolicy)>>,
    ) -> Self {
        self.rate_limit_policies = rate_limit_policies;
        self
    }

    pub(crate) fn name(&self) -> &HttpListenerName {
        &self.name
    }

    pub(crate) fn visibility(&self) -> HttpListenerVisibility {
        self.visibility.clone()
    }

    #[cfg(feature = "http3")]
    pub(super) fn missing_http3_tls(&self) -> bool {
        self.config().http3().enabled() && self.tls.is_none()
    }

    pub(crate) fn config(&self) -> &HttpServerConfig {
        &self.config
    }

    pub(crate) fn route_visibility_policy(&self) -> &HttpRouteVisibilityPolicy {
        &self.route_visibility_policy
    }

    pub(crate) fn rate_limit_tier(&self) -> Option<&HttpRateLimitTierName> {
        self.rate_limit_tier.as_ref()
    }

    /// Returns a read-only handle to the listener's eventual admission state.
    /// The handle becomes ready when the runtime initializes the listener.
    pub fn rate_limit_reader(&mut self) -> RateLimitReader {
        self.rate_limit_reader
            .get_or_insert_with(RateLimitReader::unbound)
            .clone()
    }

    pub(crate) fn build_rate_limit_registry(&self) -> Arc<RateLimitRegistry> {
        let policies = self.rate_limit_policies();
        match &self.rate_limit_reader {
            Some(reader) => reader.bind(policies),
            None => Arc::new(RateLimitRegistry::new(policies)),
        }
    }

    pub(crate) fn rate_limit_policies(
        &self,
    ) -> Arc<Vec<(HttpRateLimitTierName, HttpRateLimitTierPolicy)>> {
        Arc::clone(&self.rate_limit_policies)
    }

    pub(crate) fn into_router(self) -> Router {
        self.app_router
    }

    pub(crate) fn router(&self) -> &Router {
        &self.app_router
    }
}

#[cfg(test)]
#[path = "http_tests.rs"]
mod tests;
