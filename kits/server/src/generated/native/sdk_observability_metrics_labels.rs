// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_observability_metrics_labels.proto. Do not edit.

/// Validated route template label for HTTP metrics.
///
/// Apps should pass stable route templates such as `/readyz` or
/// `/v1/users/:user_id`, never raw paths that contain request-specific values,
/// query strings, or full URLs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteTemplate(&'static str);

/// Low-cardinality reason an HTTP request was rejected before app handling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpRejectionReason {
    /// The runtime HTTP in-flight request limit was saturated.
    ConcurrencyLimit,
    /// The request host/authority failed configured validation.
    BlockedHostAuthority,
    /// The request targeted a runtime-owned operational route from a blocked peer.
    BlockedOperationalRoute,
    /// The request targeted a route that is not exposed on this listener visibility.
    BlockedRouteVisibility,
    /// The request exceeded the configured header count limit.
    HeaderCountLimit,
    /// The request exceeded the configured aggregate header byte limit.
    HeaderBytesLimit,
    /// The request ID header was malformed and replaced.
    MalformedRequestId,
    /// The trace ID header was malformed and replaced.
    MalformedTraceId,
    /// Content-Length was malformed or ambiguous for a bounded route.
    MalformedContentLength,
    /// Forwarded/proxy headers were stripped because the peer is not trusted.
    UntrustedProxyHeaders,
    /// Forwarded host metadata from a trusted peer was malformed.
    MalformedForwardedHost,
    /// Forwarded scheme/protocol metadata from a trusted peer was malformed.
    MalformedForwardedProto,
    /// Forwarded header families disagreed on the effective external host authority.
    ConflictingForwardedHost,
    /// Forwarded header families disagreed on the effective external scheme/protocol.
    ConflictingForwardedProto,
    /// External scheme validation proved the request was not HTTPS.
    InsecureExternalScheme,
    /// The request content type was rejected before app handling completed.
    InvalidContentType,
    /// Authentication was rejected by a transport/app boundary.
    AuthRejected,
    /// Request exceeded configured route/listener rate limit.
    RateLimited,
    /// Request exceeded configured payload/body cap.
    PayloadTooLarge,
    /// gRPC request exceeded configured message cap.
    MessageTooLarge,
}

/// Low-cardinality transport label shared by HTTP/connect/gRPC metrics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportLabel {
    /// Plain HTTP/JSON.
    Http,
    /// Connect over HTTP.
    Connect,
    /// Native gRPC over HTTP/2.
    Grpc,
}

/// Low-cardinality per-tier rate limiter decision outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpRateLimitOutcome {
    /// Request consumed a token and was admitted.
    Allowed,
    /// Request was rejected due to tier/source bucket exhaustion.
    Limited,
    /// Request was rejected because the shared limiter registry reached its bucket cap.
    RegistryFull,
}

/// Low-cardinality bounded runtime queue name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeQueueLabel {
    /// Generic bounded task coordination channel.
    TaskChannel,
    /// Runtime background task tracking capacity.
    BackgroundTaskSet,
    /// WebSocket outbound queue for one managed connection.
    WebSocketOutbound,
}

/// Low-cardinality runtime app lifecycle failure outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeAppFailureOutcome {
    /// App startup or cleanup returned a typed failure.
    Failed,
    /// App startup or cleanup exceeded its bounded timeout.
    TimedOut,
}

/// Low-cardinality HTTP method label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethodLabel {
    /// HTTP `GET`.
    Get,
    /// HTTP `POST`.
    Post,
    /// HTTP `PUT`.
    Put,
    /// HTTP `PATCH`.
    Patch,
    /// HTTP `DELETE`.
    Delete,
    /// HTTP `OPTIONS`.
    Options,
    /// HTTP `HEAD`.
    Head,
    /// HTTP method outside the standard server-kit set.
    Other,
}

/// Low-cardinality HTTP status class label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpStatusClass {
    /// `1xx` responses.
    Informational,
    /// `2xx` responses.
    Success,
    /// `3xx` responses.
    Redirection,
    /// `4xx` responses.
    ClientError,
    /// `5xx` responses.
    ServerError,
}

impl HttpRejectionReason {
    /// Returns the stable metric label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConcurrencyLimit => "concurrency_limit",
            Self::BlockedHostAuthority => "blocked_host_authority",
            Self::BlockedOperationalRoute => "blocked_operational_route",
            Self::BlockedRouteVisibility => "blocked_route_visibility",
            Self::HeaderCountLimit => "header_count_limit",
            Self::HeaderBytesLimit => "header_bytes_limit",
            Self::MalformedRequestId => "malformed_request_id",
            Self::MalformedTraceId => "malformed_trace_id",
            Self::MalformedContentLength => "malformed_content_length",
            Self::UntrustedProxyHeaders => "untrusted_proxy_headers",
            Self::MalformedForwardedHost => "malformed_forwarded_host",
            Self::MalformedForwardedProto => "malformed_forwarded_proto",
            Self::ConflictingForwardedHost => "conflicting_forwarded_host",
            Self::ConflictingForwardedProto => "conflicting_forwarded_proto",
            Self::InsecureExternalScheme => "insecure_external_scheme",
            Self::InvalidContentType => "invalid_content_type",
            Self::AuthRejected => "auth_rejected",
            Self::RateLimited => "rate_limited",
            Self::PayloadTooLarge => "payload_too_large",
            Self::MessageTooLarge => "message_too_large",
        }
    }
}

impl TransportLabel {
    /// Returns the stable metric label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Connect => "connect",
            Self::Grpc => "grpc",
        }
    }
}

impl HttpRateLimitOutcome {
    /// Returns the stable metric label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Allowed => "allowed",
            Self::Limited => "limited",
            Self::RegistryFull => "registry_full",
        }
    }
}

impl RuntimeQueueLabel {
    /// Returns the stable metric label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TaskChannel => "task_channel",
            Self::BackgroundTaskSet => "background_task_set",
            Self::WebSocketOutbound => "websocket_outbound",
        }
    }
}

impl RuntimeAppFailureOutcome {
    /// Returns the stable metric label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Failed => "failed",
            Self::TimedOut => "timed_out",
        }
    }
}

impl HttpMethodLabel {
    /// Returns the stable label value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
            Self::Options => "OPTIONS",
            Self::Head => "HEAD",
            Self::Other => "OTHER",
        }
    }
}

const _: fn(&'static str) -> Result<RouteTemplate, MetricLabelError> = RouteTemplate::new;

const _: fn(RouteTemplate) -> &'static str = RouteTemplate::as_str;

const _: fn(u16) -> HttpStatusClass = HttpStatusClass::from_status_code;

impl HttpStatusClass {
    /// Returns the stable label value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Informational => "1xx",
            Self::Success => "2xx",
            Self::Redirection => "3xx",
            Self::ClientError => "4xx",
            Self::ServerError => "5xx",
        }
    }
}

#[cfg(feature = "http")]
const _: fn(&Method) -> HttpMethodLabel = HttpMethodLabel::from_method;

/// Low-cardinality route label used when Axum has no matched route template.
pub const UNKNOWN_ROUTE_TEMPLATE: &str = "/__unmatched";

/// Low-cardinality listener label used outside a named server runtime listener.
pub const UNKNOWN_LISTENER_NAME: &str = "__unknown";
