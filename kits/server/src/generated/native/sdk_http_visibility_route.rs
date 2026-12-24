// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_visibility_route.proto. Do not edit.

/// Immutable route visibility policy evaluated before app handlers run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRouteVisibilityPolicy {
    rules: Vec<HttpRouteVisibilityRule>,
    default_action: HttpRouteVisibilityDefaultAction,
}

/// Validated route prefix for a listener visibility rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRoutePrefix(String);

/// One listener-visibility rule for a stable route prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRouteVisibilityRule {
    route: HttpRoutePrefix,
    match_kind: HttpRouteMatchKind,
    visibility: HttpRouteVisibility,
    allowed_listeners: Vec<HttpListenerName>,
    rate_limit_tier: Option<HttpRateLimitTierName>,
    request_body_limit: Option<RequestBodyLimitBytes>,
    auth_policy: Option<HttpAuthPolicyName>,
}

/// Route visibility policy used by listener-level guards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpRouteVisibility {
    /// Route is reachable only through public listeners.
    PublicOnly,
    /// Route is reachable only through private listeners.
    PrivateOnly,
    /// Route is reachable only through internal listeners.
    InternalOnly,
    /// Route is reachable through public and private listeners, but not internal listeners.
    PublicAndPrivate,
    /// Route is reachable through every configured listener visibility.
    All,
    /// Route is reachable through listeners with this custom visibility class.
    Custom(HttpVisibilityClass),
}

const _: fn(&HttpRouteVisibility, &HttpListenerVisibility) -> bool =
    HttpRouteVisibility::allows_listener;

const _: fn(&HttpRoutePrefix) -> &str = HttpRoutePrefix::as_str;

const _: fn(HttpRoutePrefix, HttpRouteVisibility) -> HttpRouteVisibilityRule =
    HttpRouteVisibilityRule::new;

const _: fn(HttpRoutePrefix, HttpRouteVisibility) -> HttpRouteVisibilityRule =
    HttpRouteVisibilityRule::exact;

const _: fn(HttpRouteVisibilityRule, Vec<HttpListenerName>) -> HttpRouteVisibilityRule =
    HttpRouteVisibilityRule::with_allowed_listeners;

const _: fn(HttpRouteVisibilityRule, Option<HttpRateLimitTierName>) -> HttpRouteVisibilityRule =
    HttpRouteVisibilityRule::with_rate_limit_tier;

const _: fn(HttpRouteVisibilityRule, Option<RequestBodyLimitBytes>) -> HttpRouteVisibilityRule =
    HttpRouteVisibilityRule::with_request_body_limit;

const _: fn(HttpRouteVisibilityRule, Option<HttpAuthPolicyName>) -> HttpRouteVisibilityRule =
    HttpRouteVisibilityRule::with_auth_policy;

const _: fn(&HttpRouteVisibilityRule) -> &HttpRoutePrefix = HttpRouteVisibilityRule::prefix;

const _: fn(&HttpRouteVisibilityRule) -> HttpRouteMatchKind = HttpRouteVisibilityRule::match_kind;

const _: fn(&HttpRouteVisibilityRule) -> &HttpRouteVisibility = HttpRouteVisibilityRule::visibility;

const _: fn(&HttpRouteVisibilityRule) -> &[HttpListenerName] =
    HttpRouteVisibilityRule::allowed_listeners;

const _: fn(&HttpRouteVisibilityRule) -> Option<&HttpRateLimitTierName> =
    HttpRouteVisibilityRule::rate_limit_tier;

const _: fn(&HttpRouteVisibilityRule) -> Option<RequestBodyLimitBytes> =
    HttpRouteVisibilityRule::request_body_limit;

const _: fn(&HttpRouteVisibilityRule) -> Option<&HttpAuthPolicyName> =
    HttpRouteVisibilityRule::auth_policy;

const _: fn(
    Vec<HttpRouteVisibilityRule>,
) -> Result<HttpRouteVisibilityPolicy, HttpRoutePolicyError> =
    HttpRouteVisibilityPolicy::allow_by_default;

const _: fn(
    Vec<HttpRouteVisibilityRule>,
) -> Result<HttpRouteVisibilityPolicy, HttpRoutePolicyError> =
    HttpRouteVisibilityPolicy::deny_by_default;

const _: fn() -> HttpRouteVisibilityPolicy = HttpRouteVisibilityPolicy::allow_all;

const _: fn() -> HttpRouteVisibilityPolicy = HttpRouteVisibilityPolicy::deny_all;

const _: fn(&HttpRouteVisibilityPolicy) -> &[HttpRouteVisibilityRule] =
    HttpRouteVisibilityPolicy::rules;

type HttpRouteVisibilityPolicyAllowsRequestSignature =
    fn(&HttpRouteVisibilityPolicy, &HttpListenerName, &HttpListenerVisibility, &str) -> bool;
const _: HttpRouteVisibilityPolicyAllowsRequestSignature =
    HttpRouteVisibilityPolicy::allows_request;
