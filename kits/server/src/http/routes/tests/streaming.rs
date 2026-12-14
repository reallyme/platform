// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::super::apply_standard_router_layers;
use super::fixtures::test_http_config_with_concurrency;
use crate::config::{StreamLimitErrorReason, StreamLimits};
use crate::shutdown::ShutdownReason;
use crate::streaming::StreamShutdown;
use crate::task::ShutdownController;
use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
    http::{Request, StatusCode},
    response::Response,
    routing::post,
};
use futures_util::stream;
use http_body_util::BodyExt;
use std::{convert::Infallible, time::Duration};
use tower::ServiceExt;

const CONNECT: &str = "application/connect+proto";
const PATH: &str = "/test.v1.Events/Listen";

fn request() -> Request<Body> {
    Request::post(PATH)
        .header("host", "localhost")
        .header("content-type", CONNECT)
        .header("connect-protocol-version", "1")
        .body(Body::from(vec![0; 5]))
        .unwrap()
}

fn router() -> Router {
    let config = test_http_config_with_concurrency(Duration::from_secs(5), 4096, 1);
    let router = Router::new()
        .route(PATH, post(|| async { pending(CONNECT) }))
        .route(
            "/sse",
            post(|| async { pending("text/event-stream; charset=utf-8") }),
        )
        .route("/check", post(|| async { "ok" }));
    apply_standard_router_layers(router, &config)
}

fn pending(media: &'static str) -> Response {
    Response::builder()
        .header("content-type", media)
        .body(Body::from_stream(stream::pending::<
            Result<Bytes, Infallible>,
        >()))
        .unwrap()
}

#[test]
fn invalid_progress_budgets_are_rejected() {
    let config = test_http_config_with_concurrency(Duration::from_secs(5), 4096, 1);
    let limit = config.concurrency_limit();
    let valid = Duration::from_secs(1);
    for (duration, reason) in [
        (Duration::ZERO, StreamLimitErrorReason::Zero),
        (
            Duration::from_secs(86_401),
            StreamLimitErrorReason::AboveMaximum,
        ),
    ] {
        assert_eq!(
            StreamLimits::new(limit, duration, valid, valid),
            Err(reason)
        );
        assert_eq!(
            StreamLimits::new(limit, valid, duration, valid),
            Err(reason)
        );
        assert_eq!(
            StreamLimits::new(limit, valid, valid, duration),
            Err(reason)
        );
    }
}

#[tokio::test(start_paused = true)]
async fn connect_and_sse_share_subscription_capacity_without_starving_unary() {
    let app = router();
    let first = app.clone().oneshot(request()).await.unwrap();
    assert_eq!(first.status(), StatusCode::OK);
    let http = |path| {
        Request::post(path)
            .header("host", "localhost")
            .body(Body::empty())
            .unwrap()
    };
    assert_eq!(app.clone().oneshot(request()).await.unwrap().status(), 503);
    assert_eq!(
        app.clone().oneshot(http("/sse")).await.unwrap().status(),
        503
    );
    assert_eq!(
        app.clone().oneshot(http("/check")).await.unwrap().status(),
        200
    );
    drop(first);
    let sse = app.clone().oneshot(http("/sse")).await.unwrap();
    assert_eq!(sse.status(), 200);
    assert_eq!(app.clone().oneshot(request()).await.unwrap().status(), 503);
    drop(sse);
    assert_eq!(app.oneshot(request()).await.unwrap().status(), 200);
}

#[tokio::test(start_paused = true)]
async fn unpolled_body_retires_without_waiting_for_a_reader() {
    let app = router();
    let first = app.clone().oneshot(request()).await.unwrap();
    tokio::time::advance(Duration::from_secs(31)).await;
    tokio::task::yield_now().await;
    assert_eq!(app.oneshot(request()).await.unwrap().status(), 200);
    assert!(first.into_body().frame().await.unwrap().is_err());
}

#[tokio::test(start_paused = true)]
async fn pending_reader_observes_idle_timeout_or_shutdown() {
    for shutdown in [false, true] {
        let app = router();
        let controller = ShutdownController::new();
        let mut req = request();
        req.extensions_mut()
            .insert(StreamShutdown(controller.token()));
        let mut body = app.clone().oneshot(req).await.unwrap().into_body();
        let mut frame = Box::pin(body.frame());
        assert!(futures_util::poll!(&mut frame).is_pending());
        tokio::time::advance(Duration::from_secs(31)).await;
        assert!(futures_util::poll!(&mut frame).is_pending());
        if shutdown {
            controller.begin_shutdown(ShutdownReason::Sigterm);
        } else {
            tokio::time::advance(Duration::from_secs(90)).await;
        }
        assert!(frame.await.unwrap().is_err());
        assert!(body.frame().await.is_none());
        assert_eq!(app.oneshot(request()).await.unwrap().status(), 200);
    }
}

#[tokio::test(start_paused = true)]
async fn connect_timeout_survives_headers_and_invalid_values_are_rejected() {
    let app = router();
    for values in [vec!["-1"], vec!["12345678901"], vec!["1", "2"]] {
        let mut req = request();
        for value in values {
            req.headers_mut()
                .append("connect-timeout-ms", value.parse().unwrap());
        }
        assert_eq!(app.clone().oneshot(req).await.unwrap().status(), 400);
    }
    let mut req = request();
    req.headers_mut()
        .insert("connect-timeout-ms", "25".parse().unwrap());
    let response = app.oneshot(req).await.unwrap();
    let start = tokio::time::Instant::now();
    assert!(response.into_body().frame().await.unwrap().is_err());
    assert_eq!(start.elapsed(), Duration::from_millis(25));
}

#[tokio::test]
async fn connect_stream_preserves_message_and_terminal_envelopes() {
    use reallyme_app_kit::http_contract::HealthResponse;
    let handler = connectrpc::streaming_handler_fn(
        |_: connectrpc::RequestContext, req: HealthResponse| async move {
            connectrpc::Response::stream_ok(stream::iter([Ok(req.clone()), Ok(req)]))
        },
    );
    let rpc = connectrpc::Router::new().route_server_stream("test.v1.Events", "Listen", handler);
    let config = test_http_config_with_concurrency(Duration::from_secs(5), 4096, 1);
    let app = apply_standard_router_layers(
        Router::new().route_service(PATH, rpc.into_axum_service()),
        &config,
    );
    let response = app.oneshot(request()).await.unwrap();
    assert_eq!(response.status(), 200);
    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    assert_eq!(&body[..10], &[0; 10]);
    assert_eq!(body[10], 2);
    let end: serde_json::Value = serde_json::from_slice(&body[15..]).unwrap();
    assert!(end.get("error").is_none());
}

#[tokio::test]
async fn bidi_connect_delivers_before_client_eof_with_a_route_budget() {
    use crate::http::{
        HttpListenerName, HttpListenerVisibility, HttpRoutePrefix, HttpRouteVisibility,
        HttpRouteVisibilityPolicy, HttpRouteVisibilityRule, RequestBodyLimitBytes,
        route_visibility_layer,
    };
    use futures_util::StreamExt;
    use reallyme_app_kit::http_contract::HealthResponse;
    use std::sync::Arc;
    let echo = connectrpc::bidi_streaming_handler_fn(
        |_: connectrpc::RequestContext, requests: connectrpc::ServiceStream<HealthResponse>| async move {
            connectrpc::Response::stream_ok(requests)
        },
    );
    let rpc = connectrpc::Router::new().route_bidi_stream("test.v1.Events", "Listen", echo);
    let config = test_http_config_with_concurrency(Duration::from_secs(5), 4096, 1);
    let policy = HttpRouteVisibilityPolicy::allow_by_default(vec![
        HttpRouteVisibilityRule::exact(
            HttpRoutePrefix::new(PATH).unwrap(),
            HttpRouteVisibility::PublicOnly,
        )
        .with_request_body_limit(Some(RequestBodyLimitBytes::new(5).unwrap())),
    ])
    .unwrap();
    let layer = route_visibility_layer(
        HttpListenerName::new("public").unwrap(),
        HttpListenerVisibility::Public,
        None,
        Arc::new(Vec::new()),
        &policy,
    );
    let app = apply_standard_router_layers(
        Router::new()
            .route_service(PATH, rpc.into_axum_service())
            .layer(layer),
        &config,
    );
    let first = stream::iter([Ok::<_, Infallible>(Bytes::from_static(&[0; 5]))]);
    let (release, wait) = tokio::sync::oneshot::channel();
    let excess = stream::once(async move {
        wait.await.unwrap();
        Ok(Bytes::from_static(&[0; 5]))
    });
    let mut req = request().map(|_| Body::from_stream(first.chain(excess)));
    *req.version_mut() = axum::http::Version::HTTP_2;
    let mut output = tokio::time::timeout(Duration::from_secs(2), async {
        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), 200);
        let mut body = response.into_body();
        let first = body.frame().await.unwrap().unwrap().into_data().unwrap();
        assert_eq!(&first[..], &[0; 5]);
        body
    })
    .await
    .unwrap();
    release.send(()).unwrap();
    let terminal = output.frame().await.unwrap().unwrap().into_data().unwrap();
    assert_eq!(terminal[0], 2);
    let end: serde_json::Value = serde_json::from_slice(&terminal[5..]).unwrap();
    assert!(end.get("error").is_some());
}

#[tokio::test]
async fn unary_and_client_streaming_connect_have_distinct_envelopes() {
    use futures_util::StreamExt;
    use reallyme_app_kit::http_contract::HealthResponse;
    let unary = connectrpc::handler_fn(
        |_: connectrpc::RequestContext, req: HealthResponse| async move {
            connectrpc::Response::ok(req)
        },
    );
    let consume = connectrpc::client_streaming_handler_fn(
        |_: connectrpc::RequestContext, mut requests: connectrpc::ServiceStream<HealthResponse>| async move {
            let mut count = 0;
            while let Some(item) = requests.next().await {
                item?;
                count += 1;
            }
            assert_eq!(count, 2);
            connectrpc::Response::ok(HealthResponse::default())
        },
    );
    let rpc = connectrpc::Router::new()
        .route("test.v1.Events", "Check", unary)
        .route_client_stream("test.v1.Events", "Listen", consume);
    let config = test_http_config_with_concurrency(Duration::from_secs(5), 4096, 1);
    let app = apply_standard_router_layers(
        Router::new().fallback_service(rpc.into_axum_service()),
        &config,
    );
    let req = Request::post("/test.v1.Events/Check")
        .header("host", "localhost")
        .header("content-type", "application/proto")
        .header("connect-protocol-version", "1")
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(req).await.unwrap();
    assert_eq!(response.status(), 200);
    assert!(
        to_bytes(response.into_body(), 4096)
            .await
            .unwrap()
            .is_empty()
    );
    let req = request().map(|_| Body::from(vec![0; 10]));
    let response = app.oneshot(req).await.unwrap();
    assert_eq!(response.status(), 200);
    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    assert_eq!(&body[..6], &[0, 0, 0, 0, 0, 2]);
    let end: serde_json::Value = serde_json::from_slice(&body[10..]).unwrap();
    assert!(end.get("error").is_none());
}

#[tokio::test(start_paused = true)]
async fn reader_pause_does_not_consume_producer_idle_allowance() {
    let config = test_http_config_with_concurrency(Duration::from_secs(5), 4096, 1);
    let limits = StreamLimits::new(
        config.concurrency_limit(),
        Duration::from_secs(120),
        Duration::from_secs(2),
        Duration::from_secs(10),
    )
    .unwrap();
    let router = Router::new().route(PATH, post(|| async { pending(CONNECT) }));
    let app = apply_standard_router_layers(router, &config.with_stream_limits(limits));
    let mut body = app.oneshot(request()).await.unwrap().into_body();
    tokio::time::advance(Duration::from_secs(5)).await;
    let start = tokio::time::Instant::now();
    assert!(body.frame().await.unwrap().is_err());
    assert_eq!(start.elapsed(), Duration::from_secs(2));
}

#[tokio::test(start_paused = true)]
async fn shutdown_wakes_connect_handler_waiting_for_headers() {
    let config = test_http_config_with_concurrency(Duration::from_secs(5), 4096, 1);
    let router = Router::new().route(PATH, post(std::future::pending::<Response>));
    let app = apply_standard_router_layers(router, &config);
    let controller = ShutdownController::new();
    let mut req = request();
    req.extensions_mut()
        .insert(StreamShutdown(controller.token()));
    let mut opening = Box::pin(app.oneshot(req));
    assert!(futures_util::poll!(&mut opening).is_pending());
    let start = tokio::time::Instant::now();
    controller.begin_shutdown(ShutdownReason::Sigterm);
    assert_eq!(
        opening.await.unwrap().status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(start.elapsed(), Duration::ZERO);
}

struct DeferredBody;

impl http_body::Body for DeferredBody {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Result<http_body::Frame<Bytes>, Infallible>>> {
        std::task::Poll::Pending
    }

    fn size_hint(&self) -> http_body::SizeHint {
        http_body::SizeHint::with_exact(64)
    }
}

#[tokio::test(start_paused = true)]
async fn exact_length_does_not_release_a_pending_unary_producer() {
    let config = test_http_config_with_concurrency(Duration::from_secs(5), 4096, 1);
    let router = Router::new().route(PATH, post(|| async { Body::new(DeferredBody) }));
    let app = apply_standard_router_layers(router, &config);
    let unary = || {
        Request::post(PATH)
            .header("host", "localhost")
            .header("connect-protocol-version", "1")
            .header("connect-timeout-ms", "200")
            .header("content-type", "application/proto")
            .body(Body::empty())
            .unwrap()
    };
    let mut first = app.clone().oneshot(unary()).await.unwrap().into_body();
    assert_eq!(app.clone().oneshot(unary()).await.unwrap().status(), 503);
    let start = tokio::time::Instant::now();
    assert!(first.frame().await.unwrap().is_err());
    assert_eq!(start.elapsed(), Duration::from_millis(200));
    assert_eq!(app.oneshot(unary()).await.unwrap().status(), 200);
}

#[tokio::test(start_paused = true)]
async fn negotiated_stream_reservation_expires_with_its_request() {
    use crate::http::{HttpStreamAdmission, HttpStreamAdmissionErrorReason};
    let config = test_http_config_with_concurrency(Duration::from_secs(5), 4096, 1);
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    let router = Router::new().route(
        PATH,
        post(move |req: Request<Body>| async move {
            let admission = req
                .extensions()
                .get::<HttpStreamAdmission>()
                .unwrap()
                .clone();
            admission.try_reserve().unwrap();
            admission.try_reserve().unwrap();
            tx.try_send(admission).unwrap();
            std::future::pending::<Response>().await
        }),
    );
    let app = apply_standard_router_layers(router, &config);
    let controller = ShutdownController::new();
    let mut req = Request::post(PATH)
        .header("host", "localhost")
        .body(Body::empty())
        .unwrap();
    req.extensions_mut()
        .insert(StreamShutdown(controller.token()));
    let mut opening = Box::pin(app.oneshot(req));
    assert!(futures_util::poll!(&mut opening).is_pending());
    let admission = rx.try_recv().unwrap();
    let start = tokio::time::Instant::now();
    controller.begin_shutdown(ShutdownReason::Sigterm);
    assert_eq!(
        opening.await.unwrap().status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(start.elapsed(), Duration::ZERO);
    assert_eq!(
        admission.try_reserve(),
        Err(HttpStreamAdmissionErrorReason::Closed)
    );
}
