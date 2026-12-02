// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{TestHttpErrorReason, TestServer};
use axum::{
    Json, Router,
    routing::{get, post},
};
use futures_util::StreamExt;
use serde_json::{Value, json};
use std::time::Duration;

#[tokio::test]
async fn router_exchange_preserves_json_and_headers() {
    let router = Router::new().route(
        "/echo",
        post(|Json(value): Json<Value>| async { ([("x-test-result", "accepted")], Json(value)) }),
    );
    let response = TestServer::new(router)
        .post("/echo")
        .json(&json!({"value": 17}))
        .await
        .expect("bounded exchange");
    assert_eq!(response.status_code().as_u16(), 200);
    assert_eq!(response.headers()["x-test-result"], "accepted");
    assert_eq!(
        response.json::<Value>().expect("JSON response"),
        json!({"value": 17})
    );
}

#[tokio::test]
async fn invalid_uri_and_header_fail_before_dispatch() {
    let server = TestServer::new(Router::new());
    assert_eq!(
        server.get("http://[").await.unwrap_err(),
        TestHttpErrorReason::InvalidRequest
    );
    assert_eq!(
        server
            .get("/")
            .add_header("x-test", "bad\r\nvalue")
            .await
            .unwrap_err(),
        TestHttpErrorReason::InvalidRequest
    );
}

#[tokio::test]
async fn request_and_response_body_budgets_are_enforced() {
    let router = Router::new().route("/", get(|| async { "12345" }));
    let server = TestServer::with_limits(router, 4, Duration::from_secs(1)).expect("valid limits");
    assert_eq!(
        server.post("/").bytes(b"12345").await.unwrap_err(),
        TestHttpErrorReason::BodyTooLarge
    );
    assert_eq!(
        server.get("/").await.unwrap_err(),
        TestHttpErrorReason::BodyTooLarge
    );
}

#[tokio::test]
async fn deadline_covers_router_dispatch() {
    let router = Router::new().route("/", get(std::future::pending::<&'static str>));
    let server =
        TestServer::with_limits(router, 64, Duration::from_millis(10)).expect("valid limits");
    assert_eq!(
        server.get("/").await.unwrap_err(),
        TestHttpErrorReason::Timeout
    );
}

#[tokio::test]
async fn malformed_response_data_has_typed_errors_and_redacted_debug() {
    let router = Router::new().route(
        "/",
        get(|| async { axum::body::Bytes::from_static(&[0xff_u8, 0x00]) }),
    );
    let response = TestServer::new(router)
        .get("/")
        .await
        .expect("bounded response");
    assert_eq!(response.text(), Err(TestHttpErrorReason::InvalidUtf8));
    assert_eq!(
        response.json::<Value>(),
        Err(TestHttpErrorReason::InvalidJson)
    );
    assert!(!format!("{response:?}").contains("body"));
}

#[test]
fn invalid_limits_are_rejected() {
    for (bytes, timeout) in [
        (0, Duration::from_secs(1)),
        (1, Duration::ZERO),
        (usize::MAX, Duration::from_secs(1)),
        (1, Duration::from_secs(61)),
    ] {
        assert!(matches!(
            TestServer::with_limits(Router::new(), bytes, timeout),
            Err(TestHttpErrorReason::InvalidLimits)
        ));
    }
}

#[tokio::test]
async fn unknown_length_response_cannot_exceed_body_budget() {
    let router = Router::new().route(
        "/",
        get(|| async {
            axum::body::Body::from_stream(futures_util::stream::iter([
                Ok::<_, std::io::Error>(axum::body::Bytes::from_static(b"123")),
                Ok(axum::body::Bytes::from_static(b"456")),
            ]))
        }),
    );
    let server = TestServer::with_limits(router, 5, Duration::from_secs(1)).expect("limits");
    assert_eq!(
        server.get("/").await.unwrap_err(),
        TestHttpErrorReason::BodyTooLarge
    );
}

#[tokio::test]
async fn ready_empty_frames_have_an_independent_limit() {
    let router = Router::new().route(
        "/",
        get(|| async {
            axum::body::Body::from_stream(
                futures_util::stream::repeat(Ok::<_, std::io::ErrorKind>(axum::body::Bytes::new()))
                    .map(|chunk| chunk.map_err(std::io::Error::from)),
            )
        }),
    );
    let server = TestServer::new(router);
    assert_eq!(
        server.get("/").await.unwrap_err(),
        TestHttpErrorReason::FrameLimitExceeded
    );
}

#[tokio::test]
async fn deadline_covers_stalled_response_body() {
    let router = Router::new().route(
        "/",
        get(|| async {
            axum::body::Body::from_stream(futures_util::stream::pending::<
                Result<axum::body::Bytes, std::io::Error>,
            >())
        }),
    );
    let server = TestServer::with_limits(router, 64, Duration::from_millis(10)).expect("limits");
    assert_eq!(
        server.get("/").await.unwrap_err(),
        TestHttpErrorReason::Timeout
    );
}

#[tokio::test]
async fn serialized_json_obeys_request_budget() {
    let server = TestServer::with_limits(Router::new(), 4, Duration::from_secs(1)).expect("limits");
    assert_eq!(
        server.post("/").json(&"12345").await.unwrap_err(),
        TestHttpErrorReason::BodyTooLarge
    );
}

#[tokio::test]
async fn host_header_follows_absolute_uri_and_preserves_explicit_headers() {
    let router = Router::new().route(
        "/",
        get(|headers: axum::http::HeaderMap| async move {
            headers
                .get("host")
                .expect("host")
                .to_str()
                .expect("ASCII host")
                .to_owned()
        }),
    );
    let server = TestServer::new(router);
    let response = server
        .get("https://api.example.test/")
        .await
        .expect("absolute URI");
    assert_eq!(response.text().expect("text"), "api.example.test");
    let response = server
        .get("/")
        .add_header("host", "explicit.example.test")
        .await
        .expect("explicit host");
    assert_eq!(response.text().expect("text"), "explicit.example.test");
}
