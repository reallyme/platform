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
    body::{Body, Bytes},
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

#[tokio::test(start_paused = true)]
async fn caller_cannot_extend_ordinary_connect_body_lifetime() {
    let config = test_http_config_with_concurrency(Duration::from_secs(5), 4096, 1);
    let lifetime = StreamLimits::for_listener(config.concurrency_limit()).lifetime();
    let router = Router::new().route(
        PATH,
        post(|| async {
            Body::from_stream(stream::repeat_with(|| {
                Ok::<_, Infallible>(Bytes::from_static(b"x"))
            }))
        }),
    );
    let app = apply_standard_router_layers(router, &config);
    let unary = || {
        Request::post(PATH)
            .header("host", "localhost")
            .header("connect-protocol-version", "1")
            .header("connect-timeout-ms", "9999999999")
            .header("content-type", "application/proto")
            .body(Body::empty())
            .unwrap()
    };
    let mut body = app.clone().oneshot(unary()).await.unwrap().into_body();
    // Keep making progress so only the absolute lifetime can end the reply.
    let started = tokio::time::Instant::now();
    while started.elapsed() < lifetime {
        assert!(body.frame().await.unwrap().is_ok());
        tokio::time::advance(Duration::from_secs(1)).await;
    }
    assert!(body.frame().await.unwrap().is_err());
    assert!(body.frame().await.is_none());
    assert_eq!(app.oneshot(unary()).await.unwrap().status(), StatusCode::OK);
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
