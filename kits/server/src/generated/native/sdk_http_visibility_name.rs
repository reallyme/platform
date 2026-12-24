// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_visibility_name.proto. Do not edit.

/// Validated custom listener visibility class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpVisibilityClass(String);

/// Validated low-cardinality auth policy name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpAuthPolicyName(String);

/// Validated low-cardinality rate-limit tier name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HttpRateLimitTierName(Arc<str>);

/// Validated listener name used in route policy and operational diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpListenerName(Arc<str>);

/// Runtime-attached identity for the HTTP listener that accepted a request.
///
/// This value is inserted by server-kit middleware after the socket listener is
/// selected. It is intentionally not derived from `Host`, `Forwarded`,
/// `X-Forwarded-*`, or any other client-controlled header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpListenerIdentity {
    name: HttpListenerName,
    visibility: HttpListenerVisibility,
    local_socket_addr: Option<std::net::SocketAddr>,
}

/// Network visibility assigned to one concrete HTTP listener.
///
/// Listener visibility is intentionally runtime-owned and derived from server
/// composition, not request headers. This lets the runtime reject private-only
/// routes on public sockets before app logic runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpListenerVisibility {
    /// Public ingress listener, normally behind Cloudflare, Nginx, or a load balancer.
    Public,
    /// Private listener bound to loopback/VPC/LAN addresses for trusted internal callers.
    Private,
    /// Internal-only listener for administrative or process-local traffic.
    Internal,
    /// Custom deployment-defined visibility class.
    Custom(HttpVisibilityClass),
}

const _: fn(&HttpVisibilityClass) -> &str = HttpVisibilityClass::as_str;

const _: fn(&HttpRateLimitTierName) -> &str = HttpRateLimitTierName::as_str;

const _: fn(&HttpAuthPolicyName) -> &str = HttpAuthPolicyName::as_str;

const _: fn(&HttpListenerName) -> &str = HttpListenerName::as_str;

const _: fn(&HttpListenerIdentity) -> &HttpListenerName = HttpListenerIdentity::name;

const _: fn(&HttpListenerIdentity) -> &HttpListenerVisibility = HttpListenerIdentity::visibility;

const _: fn(&HttpListenerIdentity) -> Option<std::net::SocketAddr> =
    HttpListenerIdentity::local_socket_addr;
