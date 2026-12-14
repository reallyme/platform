// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::runtime::RateLimitRegistry;
use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tonic::body::Body as TonicBody;
use tonic::codegen::http::{Request, Response};
use tower::limit::ConcurrencyLimitLayer;
use tower::load_shed::LoadShedLayer;
use tower::{Layer, Service, ServiceBuilder, ServiceExt, service_fn};

use super::{GrpcPolicy, grpc_policy_layer};
use crate::config::{
    DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT, StreamLimits, TrustedProxyHeaders, TrustedProxyRange,
};
use crate::runtime::GrpcMethodPolicy;
use crate::runtime::RateLimitSourceIdentity;

#[test]
fn grpc_source_identity_uses_tonic_tcp_peer_metadata() {
    let mut request = Request::new(TonicBody::empty());
    let peer: std::net::SocketAddr = "[::ffff:192.0.2.5]:34567"
        .parse()
        .expect("valid mapped peer fixture");
    request
        .extensions_mut()
        .insert(tonic::transport::server::TcpConnectInfo {
            local_addr: None,
            remote_addr: Some(peer),
        });

    assert_eq!(super::request_peer_ip(&request), Some(peer.ip()));
}

#[test]
fn grpc_trusted_proxy_uses_nearest_untrusted_x_forwarded_for_hop() {
    let mut request = Request::new(TonicBody::empty());
    request
        .extensions_mut()
        .insert(tonic::transport::server::TcpConnectInfo {
            local_addr: None,
            remote_addr: Some("10.1.2.3:4222".parse().expect("trusted peer fixture")),
        });
    request.headers_mut().insert(
        "x-forwarded-for",
        "6.6.6.6, 203.0.113.9"
            .parse()
            .expect("valid header fixture"),
    );
    let trusted = TrustedProxyHeaders::trust_configured_proxies(vec![
        TrustedProxyRange::parse("10.0.0.0/8").expect("valid range fixture"),
    ])
    .expect("nonempty trusted range fixture");

    assert_eq!(
        super::request_source_identity(&request, &trusted),
        RateLimitSourceIdentity::ForwardedIp(
            "203.0.113.9".parse().expect("valid client IP fixture")
        )
    );

    let untrusted = TrustedProxyHeaders::ignore_all();
    assert!(matches!(
        super::request_source_identity(&request, &untrusted),
        RateLimitSourceIdentity::PeerIp(_)
    ));
}

#[tokio::test(start_paused = true)]
async fn caller_cannot_extend_ordinary_grpc_lifetime() {
    use crate::grpc::GrpcTimeout;
    use std::time::Duration;
    use tokio::time::Instant;

    let limit = DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT;
    let defaults = StreamLimits::for_listener(limit);
    let longer = GrpcTimeout::new(Duration::from_secs(900)).unwrap();
    for (maximum, requested, expected) in [
        (None, "99999999H", defaults.lifetime()),
        (None, "1S", Duration::from_secs(1)),
        (Some(longer), "800S", Duration::from_secs(800)),
    ] {
        let policy = GrpcPolicy::new(
            Arc::from("grpc-public"),
            maximum,
            false,
            Vec::new(),
            Arc::new(RateLimitRegistry::new(Arc::new(Vec::new()))),
            (limit, defaults),
            None,
        );
        let inner = service_fn(|_: Request<TonicBody>| {
            std::future::pending::<Result<Response<TonicBody>, Infallible>>()
        });
        let request = Request::builder()
            .uri("/grpc.health.v1.Health/Check")
            .header("grpc-timeout", requested)
            .body(TonicBody::empty())
            .unwrap();
        let start = Instant::now();
        let response = grpc_policy_layer(policy)
            .layer(inner)
            .oneshot(request)
            .await
            .unwrap();
        assert_eq!(response.headers()["grpc-status"], "4");
        assert_eq!(start.elapsed(), expected);
    }
}

#[tokio::test]
async fn malformed_grpc_deadlines_are_rejected_before_handler() {
    let called = Arc::new(AtomicBool::new(false));
    let called_inner = Arc::clone(&called);
    let inner = service_fn(move |_: Request<TonicBody>| {
        called_inner.store(true, Ordering::SeqCst);
        async move { Ok::<Response<TonicBody>, Infallible>(Response::new(TonicBody::empty())) }
    });
    let policy = GrpcPolicy::new(
        Arc::<str>::from("grpc-public"),
        None,
        true,
        Vec::new(),
        Arc::new(RateLimitRegistry::new(Arc::new(Vec::new()))),
        (
            DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT,
            StreamLimits::for_listener(DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT),
        ),
        None,
    );
    let mut service = grpc_policy_layer(policy).layer(inner);

    for malformed in ["+1S", " 2S", "abc", "9999999999S"] {
        let request = Request::builder()
            .uri("/reallyme.api.v1.ApiStatusService/GetStatus")
            .header("grpc-timeout", malformed)
            .body(TonicBody::empty())
            .expect("valid grpc request fixture");
        let response = service
            .ready()
            .await
            .expect("service should be ready")
            .call(request)
            .await
            .expect("policy response should succeed");
        assert_eq!(response.headers().get("grpc-status").expect("status"), "3");
    }
    let request = Request::builder()
        .uri("/reallyme.api.v1.ApiStatusService/GetStatus")
        .header("grpc-timeout", "1S")
        .header("grpc-timeout", "2S")
        .body(TonicBody::empty())
        .expect("duplicate deadline fixture");
    let response = service
        .ready()
        .await
        .expect("service should be ready")
        .call(request)
        .await
        .expect("policy response should succeed");
    assert_eq!(response.headers().get("grpc-status").expect("status"), "3");
    assert!(!called.load(Ordering::SeqCst));
}

#[tokio::test]
async fn method_content_length_limit_rejects_early_with_resource_exhausted() {
    let called = Arc::new(AtomicBool::new(false));
    let called_inner = Arc::clone(&called);
    let inner = service_fn(move |_: Request<TonicBody>| {
        called_inner.store(true, Ordering::SeqCst);
        async move { Ok::<Response<TonicBody>, Infallible>(Response::new(TonicBody::empty())) }
    });

    let policy = GrpcPolicy::new(
        Arc::<str>::from("grpc-public"),
        None,
        false,
        vec![GrpcMethodPolicy::new(
            String::from("/reallyme.api.v1.ApiStatusService/GetStatus"),
            None,
            Some(16),
        )],
        Arc::new(RateLimitRegistry::new(Arc::new(Vec::new()))),
        (
            DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT,
            StreamLimits::for_listener(DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT),
        ),
        None,
    );
    let mut service = grpc_policy_layer(policy).layer(inner);

    let request = Request::builder()
        .uri("/reallyme.api.v1.ApiStatusService/GetStatus")
        .header("content-length", "1024")
        .body(TonicBody::empty())
        .expect("valid grpc request");

    let response = service
        .ready()
        .await
        .expect("service should be ready")
        .call(request)
        .await
        .expect("policy response should succeed");

    assert_eq!(
        response
            .headers()
            .get("grpc-status")
            .expect("grpc-status header should be present"),
        "8"
    );
    assert_eq!(
        response
            .headers()
            .get("grpc-message")
            .expect("grpc-message header should be present"),
        "message_too_large"
    );
    assert!(
        !called.load(Ordering::SeqCst),
        "inner handler should not run for early advisory reject"
    );
}

#[tokio::test]
async fn saturated_grpc_service_returns_resource_exhausted_without_waiting() {
    let started = Arc::new(tokio::sync::Notify::new());
    let started_inner = Arc::clone(&started);
    let inner = service_fn(move |_: Request<TonicBody>| {
        let started_inner = Arc::clone(&started_inner);
        async move {
            started_inner.notify_one();
            std::future::pending::<Result<Response<TonicBody>, Infallible>>().await
        }
    });
    let policy = GrpcPolicy::new(
        Arc::<str>::from("grpc-public"),
        None,
        false,
        Vec::new(),
        Arc::new(RateLimitRegistry::new(Arc::new(Vec::new()))),
        (
            DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT,
            StreamLimits::for_listener(DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT),
        ),
        None,
    );
    let mut service = ServiceBuilder::new()
        .layer(grpc_policy_layer(policy))
        .layer(LoadShedLayer::new())
        .layer(ConcurrencyLimitLayer::new(1))
        .service(inner);
    let first = service
        .ready()
        .await
        .expect("first request ready")
        .call(Request::new(TonicBody::empty()));
    let first_task = tokio::spawn(first);
    started.notified().await;

    let second = tokio::time::timeout(std::time::Duration::from_millis(100), async {
        service
            .ready()
            .await
            .expect("policy remains ready at capacity")
            .call(Request::new(TonicBody::empty()))
            .await
            .expect("policy maps shedding to a response")
    })
    .await
    .expect("saturated request must not wait for first-request timeout");
    assert_eq!(second.headers().get("grpc-status").expect("status"), "8");
    assert_eq!(
        second.headers().get("grpc-message").expect("message"),
        "concurrency_limit"
    );
    first_task.abort();
}

#[tokio::test(start_paused = true)]
async fn shutdown_interrupts_declared_stream_before_headers() {
    let controller = crate::task::ShutdownController::new();
    let path = "/test.v1.Feed/Listen";
    let policy = GrpcPolicy::new(
        Arc::from("grpc"),
        None,
        false,
        vec![GrpcMethodPolicy::new(path.to_owned(), None, None).with_streaming()],
        Arc::new(RateLimitRegistry::new(Arc::new(Vec::new()))),
        (
            DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT,
            StreamLimits::for_listener(DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT),
        ),
        Some(controller.token()),
    );
    let inner = service_fn(|_: Request<TonicBody>| {
        std::future::pending::<Result<Response<TonicBody>, Infallible>>()
    });
    let request = Request::builder()
        .uri(path)
        .body(TonicBody::empty())
        .unwrap();
    let mut opening = Box::pin(grpc_policy_layer(policy).layer(inner).oneshot(request));
    assert!(futures_util::poll!(&mut opening).is_pending());
    let start = tokio::time::Instant::now();
    controller.begin_shutdown(crate::shutdown::ShutdownReason::Sigterm);
    let response = opening.await.unwrap();
    assert_eq!(response.headers()["grpc-status"], "14");
    assert_eq!(start.elapsed(), std::time::Duration::ZERO);
}
