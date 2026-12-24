// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::convert::Infallible;
use std::future::Future;
use std::marker::PhantomData;
use std::net::IpAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};

use axum::extract::connect_info::ConnectInfo;
use pin_project_lite::pin_project;
use tonic::body::Body as TonicBody;
use tonic::codegen::http;
use tonic::codegen::http::header::CONTENT_LENGTH;
use tonic::codegen::http::{Request, Response, StatusCode};

use super::stream_admission::{GrpcAdmission, attach};
use crate::config::{RuntimeConcurrencyLimit, StreamLimits, TrustedProxyHeaders};
use crate::grpc::{GRPC_TIMEOUT_METADATA_KEY, GrpcTimeout, deadline::parse_timeout};
use crate::http::ForwardedClientIp;
use crate::http::{client_ip_from_x_forwarded_for, read_trusted_metadata};
use crate::runtime::connection_guard::BoundedTcpConnectInfo;
use crate::runtime::{GrpcMethodPolicy, RateLimitRegistry, RateLimitSourceIdentity};
use crate::streaming::StreamLease;
use crate::task::ShutdownToken;

const GRPC_CONTENT_TYPE: &str = "application/grpc";
const GRPC_STATUS_DEADLINE_EXCEEDED: &str = "4";
const GRPC_STATUS_RESOURCE_EXHAUSTED: &str = "8";
const GRPC_STATUS_INVALID_ARGUMENT: &str = "3";
const GRPC_STATUS_OUT_OF_RANGE: &str = "11";
const GRPC_STATUS_INTERNAL: &str = "13";
const GRPC_STATUS_UNAVAILABLE: &str = "14";
const UNKNOWN_GRPC_METHOD_ROUTE: &str = "/__unknown_grpc_method";

include!("../generated/native/sdk_grpc_policy.rs");

enum DeadlineErrorReason {
    Invalid,
    Missing,
    TooLong,
}

impl DeadlineErrorReason {
    fn response(self) -> Response<TonicBody> {
        match self {
            Self::Invalid => grpc_status_response(GRPC_STATUS_INVALID_ARGUMENT, "invalid_deadline"),
            Self::Missing => {
                grpc_status_response(GRPC_STATUS_INVALID_ARGUMENT, "deadline_required")
            }
            Self::TooLong => grpc_status_response(GRPC_STATUS_OUT_OF_RANGE, "deadline_exceeds_max"),
        }
    }
}

impl GrpcPolicy {
    fn effective_timeout(
        &self,
        headers: &http::HeaderMap,
    ) -> Result<Option<GrpcTimeout>, DeadlineErrorReason> {
        let mut deadlines = headers.get_all(GRPC_TIMEOUT_METADATA_KEY).iter();
        let Some(value) = deadlines.next() else {
            return if self.deadline_required {
                Err(DeadlineErrorReason::Missing)
            } else {
                Ok(self.max_timeout)
            };
        };
        if deadlines.next().is_some() {
            return Err(DeadlineErrorReason::Invalid);
        }
        let timeout = parse_timeout(value.as_bytes()).map_err(|_| DeadlineErrorReason::Invalid)?;
        if self.max_timeout.is_some_and(|maximum| timeout > maximum) {
            return Err(DeadlineErrorReason::TooLong);
        }
        Ok(Some(timeout))
    }

    /// Creates a gRPC policy from validated server composition.
    pub(crate) fn new(
        listener_name: Arc<str>,
        max_timeout: Option<GrpcTimeout>,
        deadline_required: bool,
        method_policies: Vec<GrpcMethodPolicy>,
        rate_limit_registry: Arc<RateLimitRegistry>,
        limits: (RuntimeConcurrencyLimit, StreamLimits),
        shutdown: Option<ShutdownToken>,
    ) -> Self {
        Self {
            listener_name,
            max_timeout,
            deadline_required,
            method_policies: Arc::new(method_policies),
            rate_limit_registry,
            trusted_proxy_headers: TrustedProxyHeaders::ignore_all(),
            admission: GrpcAdmission::new(limits.0, limits.1, max_timeout, shutdown),
        }
    }

    /// Selects the ingress ranges permitted to supply X-Forwarded-For.
    pub(crate) fn with_trusted_proxy_headers(mut self, headers: TrustedProxyHeaders) -> Self {
        self.trusted_proxy_headers = headers;
        self
    }
}

mod middleware;
pub(crate) use middleware::grpc_policy_layer;

pin_project! {
    /// Response future for the gRPC policy middleware.
    pub(crate) struct GrpcPolicyResponseFuture<F, E> {
        #[pin]
        state: GrpcPolicyResponseFutureState<F, E>,
    }
}

pin_project! {
    #[project = GrpcPolicyResponseFutureStateProj]
    enum GrpcPolicyResponseFutureState<F, E> {
        Inner {
            #[pin]
            inner: F,
            error: PhantomData<E>,
            lease: Option<StreamLease>,
            shutdown: Option<futures_util::future::BoxFuture<'static, ()>>,
            #[pin]
            deadline: tokio::time::Sleep,
        },
        Ready {
            response: Option<Response<TonicBody>>,
        },
    }
}

impl<F, E> GrpcPolicyResponseFuture<F, E> {
    fn inner(inner: F, lease: StreamLease) -> Self {
        Self {
            state: GrpcPolicyResponseFutureState::Inner {
                inner,
                error: PhantomData,
                deadline: tokio::time::sleep_until(lease.deadline),
                shutdown: lease.shutdown_signal(),
                lease: Some(lease),
            },
        }
    }

    fn ready(response: Response<TonicBody>) -> Self {
        Self {
            state: GrpcPolicyResponseFutureState::Ready {
                response: Some(response),
            },
        }
    }
}

impl<F, E> Future for GrpcPolicyResponseFuture<F, E>
where
    F: Future<Output = Result<Response<TonicBody>, E>>,
{
    type Output = Result<Response<TonicBody>, Infallible>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();
        let response = match this.state.project() {
            GrpcPolicyResponseFutureStateProj::Inner {
                inner,
                lease,
                shutdown,
                deadline,
                ..
            } => {
                if shutdown
                    .as_mut()
                    .is_some_and(|wait| wait.as_mut().poll(cx).is_ready())
                {
                    return Poll::Ready(Ok(grpc_status_response(
                        GRPC_STATUS_UNAVAILABLE,
                        "draining",
                    )));
                }
                if deadline.poll(cx).is_ready() {
                    return Poll::Ready(Ok(grpc_status_response(
                        GRPC_STATUS_DEADLINE_EXCEEDED,
                        "deadline_exceeded",
                    )));
                }
                match (ready!(inner.poll(cx)), lease.take()) {
                    (Ok(response), Some(lease)) => attach(response, lease),
                    (Err(_), _) => grpc_resource_exhausted_response("concurrency_limit"),
                    (_, None) => grpc_status_response(GRPC_STATUS_INTERNAL, "internal"),
                }
            }
            GrpcPolicyResponseFutureStateProj::Ready { response } => response
                .take()
                .unwrap_or_else(|| grpc_status_response(GRPC_STATUS_INTERNAL, "internal")),
        };
        Poll::Ready(Ok(response))
    }
}

fn grpc_resource_exhausted_response(message: &'static str) -> Response<TonicBody> {
    grpc_status_response(GRPC_STATUS_RESOURCE_EXHAUSTED, message)
}

fn grpc_status_response(status: &'static str, message: &'static str) -> Response<TonicBody> {
    let mut response = Response::new(TonicBody::empty());
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        http::header::CONTENT_TYPE,
        http::HeaderValue::from_static(GRPC_CONTENT_TYPE),
    );
    response.headers_mut().insert(
        http::HeaderName::from_static("grpc-status"),
        http::HeaderValue::from_static(status),
    );
    response.headers_mut().insert(
        http::HeaderName::from_static("grpc-message"),
        http::HeaderValue::from_static(message),
    );
    response
}

fn request_exceeds_body_limit(request: &Request<TonicBody>, max_bytes: usize) -> bool {
    // Early/advisory guard only: header-based and intentionally fail-open when
    // `Content-Length` is absent or malformed. Authoritative inbound size
    // enforcement is tonic decode limits.
    let Some(value) = request.headers().get(CONTENT_LENGTH) else {
        return false;
    };
    let Ok(value) = value.to_str() else {
        return false;
    };
    let Ok(content_length) = value.parse::<usize>() else {
        return false;
    };
    content_length > max_bytes
}

fn request_source_identity(
    request: &Request<TonicBody>,
    trusted_proxy_headers: &TrustedProxyHeaders,
) -> RateLimitSourceIdentity {
    // Interceptors that authenticate a service run inside this transport
    // policy layer. A principal is therefore unavailable at this boundary.
    if let Some(peer_ip) = request_peer_ip(request) {
        let trusted_peer = trusted_proxy_headers.trusts_peer(Some(peer_ip));
        if let Some(forwarded_ip) = read_trusted_metadata(trusted_peer, true, || {
            request_source_forwarded_ip(request).or_else(|| {
                client_ip_from_x_forwarded_for(request.headers(), trusted_proxy_headers)
            })
        })
        .flatten()
        {
            return RateLimitSourceIdentity::ForwardedIp(forwarded_ip);
        }
        return RateLimitSourceIdentity::PeerIp(peer_ip);
    }

    RateLimitSourceIdentity::Anonymous
}

fn request_source_forwarded_ip(request: &Request<TonicBody>) -> Option<IpAddr> {
    request
        .extensions()
        .get::<ForwardedClientIp>()
        .map(|client_ip| (*client_ip).into_ip_addr())
}

fn request_peer_ip(request: &Request<TonicBody>) -> Option<IpAddr> {
    request
        .extensions()
        .get::<BoundedTcpConnectInfo>()
        .and_then(BoundedTcpConnectInfo::remote_addr)
        .map(|address| address.ip())
        .or_else(|| {
            request
                .extensions()
                .get::<ConnectInfo<std::net::SocketAddr>>()
                .map(|connect_info| connect_info.0.ip())
        })
        .or_else(|| {
            request
                .extensions()
                .get::<tonic::transport::server::TcpConnectInfo>()
                .and_then(|connect_info| connect_info.remote_addr())
                .map(|address| address.ip())
        })
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
