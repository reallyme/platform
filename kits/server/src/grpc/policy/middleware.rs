// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Tower adaptation and admission of native gRPC calls.

use metrics::SharedString;
use std::sync::Arc;
use std::task::{Context, Poll};
use tonic::body::Body as TonicBody;
use tonic::codegen::http::{Request, Response};
use tower::{Layer, Service};

use super::{
    GrpcPolicy, GrpcPolicyResponseFuture, UNKNOWN_GRPC_METHOD_ROUTE,
    grpc_resource_exhausted_response, request_exceeds_body_limit, request_source_identity,
};
use crate::observability::{
    HttpMethodLabel, HttpRateLimitOutcome, HttpRejectionReason, MetricRouteTemplateLabel,
    TransportLabel, record_http_rate_limit_decision_for_route_template_with_transport,
    record_http_request_rejected_for_route_template_with_transport,
};
use crate::runtime::connection_guard::BoundedTcpConnectInfo;
use crate::runtime::{GrpcMethodPolicy, RateLimitDecision};

/// Wraps a tonic service with native-gRPC deadline/size/rate policy checks.
///
/// IMPORTANT:
/// - Authoritative inbound message-size enforcement is tonic decode limits
///   (`max_decoding_message_bytes`) configured on the server/service.
/// - `max_request_message_bytes` here is an early/advisory guard based on
///   `Content-Length` and is not full streaming byte accounting.
pub(crate) fn grpc_policy_layer(policy: GrpcPolicy) -> GrpcPolicyLayer {
    GrpcPolicyLayer { policy }
}

#[derive(Clone)]
pub(crate) struct GrpcPolicyLayer {
    policy: GrpcPolicy,
}

impl<S> Layer<S> for GrpcPolicyLayer {
    type Service = GrpcPolicyService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        GrpcPolicyService {
            inner,
            policy: self.policy.clone(),
        }
    }
}

#[derive(Clone)]
pub(crate) struct GrpcPolicyService<S> {
    inner: S,
    policy: GrpcPolicy,
}

impl<S> Service<Request<TonicBody>> for GrpcPolicyService<S>
where
    S: Service<Request<TonicBody>, Response = Response<TonicBody>>,
    S::Future: Send + 'static,
    S::Error: Send + 'static,
{
    type Response = Response<TonicBody>;
    type Error = std::convert::Infallible;
    type Future = GrpcPolicyResponseFuture<S::Future, S::Error>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx).map(|result| {
            // A load-shed inner service reports readiness even at capacity;
            // its call error is converted into a valid gRPC status below.
            let _ = result;
            Ok(())
        })
    }

    fn call(&mut self, mut request: Request<TonicBody>) -> Self::Future {
        attach_connection_metadata(&mut request);
        let method_path = request.uri().path();
        let matching_policy = self
            .policy
            .method_policies
            .iter()
            .find(|policy| policy.method() == method_path);
        let route_template = matching_policy
            .map(|policy| MetricRouteTemplateLabel::from_runtime_route_template(policy.method()))
            .unwrap_or_else(|| {
                MetricRouteTemplateLabel::from_runtime_route_template(UNKNOWN_GRPC_METHOD_ROUTE)
            });
        let listener_name = SharedString::from_shared(Arc::clone(&self.policy.listener_name));

        let timeout = match self.policy.effective_timeout(request.headers()) {
            Ok(timeout) => timeout,
            Err(reason) => return GrpcPolicyResponseFuture::ready(reason.response()),
        };

        if let Some(max_request_message_bytes) =
            matching_policy.and_then(GrpcMethodPolicy::max_request_message_bytes)
            && request_exceeds_body_limit(&request, max_request_message_bytes)
        {
            record_http_request_rejected_for_route_template_with_transport(
                listener_name,
                TransportLabel::Grpc,
                HttpMethodLabel::Post,
                &route_template,
                HttpRejectionReason::MessageTooLarge,
            );
            return GrpcPolicyResponseFuture::ready(grpc_resource_exhausted_response(
                "message_too_large",
            ));
        }

        if let Some(rate_limit_tier) = matching_policy.and_then(GrpcMethodPolicy::rate_limit_tier) {
            let source_identity =
                request_source_identity(&request, &self.policy.trusted_proxy_headers);
            let decision = self
                .policy
                .rate_limit_registry
                .allow(rate_limit_tier, source_identity);
            let outcome = match decision {
                RateLimitDecision::Allowed => None,
                RateLimitDecision::SourceLimitReached => Some(HttpRateLimitOutcome::Limited),
                RateLimitDecision::RegistryFull => Some(HttpRateLimitOutcome::RegistryFull),
            };
            if let Some(outcome) = outcome {
                record_http_rate_limit_decision_for_route_template_with_transport(
                    listener_name.clone(),
                    TransportLabel::Grpc,
                    HttpMethodLabel::Post,
                    &route_template,
                    SharedString::from_shared(rate_limit_tier.clone_shared()),
                    outcome,
                );
                record_http_request_rejected_for_route_template_with_transport(
                    listener_name,
                    TransportLabel::Grpc,
                    HttpMethodLabel::Post,
                    &route_template,
                    HttpRejectionReason::RateLimited,
                );
                return GrpcPolicyResponseFuture::ready(grpc_resource_exhausted_response(
                    "rate_limited",
                ));
            }
            record_http_rate_limit_decision_for_route_template_with_transport(
                listener_name,
                TransportLabel::Grpc,
                HttpMethodLabel::Post,
                &route_template,
                SharedString::from_shared(rate_limit_tier.clone_shared()),
                HttpRateLimitOutcome::Allowed,
            );
        }

        let streaming = method_path == "/grpc.health.v1.Health/Watch"
            || matching_policy.is_some_and(GrpcMethodPolicy::is_streaming);
        let Some(lease) = self.policy.admission.admit(streaming, timeout) else {
            return GrpcPolicyResponseFuture::ready(grpc_resource_exhausted_response(
                "concurrency_limit",
            ));
        };
        GrpcPolicyResponseFuture::inner(self.inner.call(request), lease)
    }
}

fn attach_connection_metadata(request: &mut Request<TonicBody>) {
    if let Some(connection) = request.extensions().get::<BoundedTcpConnectInfo>() {
        connection.mark_first_request_seen();
        // Preserve tonic's public TCP connection extension for app-owned
        // interceptors and handlers after replacing the IO Connected type.
        let tcp = connection.tcp_connect_info();
        #[cfg(feature = "mtls")]
        if let Some(client) = connection.client.clone() {
            client.attach(request.extensions_mut());
        }
        request.extensions_mut().insert(tcp);
    }
}
