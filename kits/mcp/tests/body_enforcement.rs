// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "native")]
#![allow(clippy::unwrap_used)]

use std::convert::Infallible;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use bytes::Bytes;
use futures_util::stream;
use reallyme_mcp_kit::{
    AppHttpMountPath, McpEndpointPolicy, stateful_mcp_router, stateless_mcp_router,
};
use rmcp::ServerHandler;
use rmcp::transport::streamable_http_server::StreamableHttpServerConfig;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::{sync::oneshot, time::timeout};
use tower::ServiceExt;

#[derive(Clone)]
struct Fixture;

impl ServerHandler for Fixture {}

fn router(policy: McpEndpointPolicy) -> Router {
    stateless_mcp_router(&AppHttpMountPath::new("/mcp").unwrap(), policy, Fixture)
}

async fn post(router: Router, host: &str, body: Body) -> Response {
    let request = Request::post("/mcp")
        .header(header::HOST, host)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .body(body)
        .unwrap();
    router.oneshot(request).await.unwrap()
}

async fn assert_rejected(response: Response, status: StatusCode, message: &str) {
    assert_eq!(response.status(), status);
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    let body = to_bytes(response.into_body(), 1_024).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["error"]["message"], message);
}

#[tokio::test(start_paused = true)]
async fn body_deadline_covers_stalls_and_accumulated_read_time() {
    let policy = McpEndpointPolicy::default()
        .with_body_read_timeout(Duration::from_millis(25))
        .unwrap();
    let router = router(policy);
    let stalled = Body::from_stream(stream::pending::<Result<Bytes, Infallible>>());
    let slow = Body::from_stream(stream::unfold(0, |part| async move {
        let bytes = match part {
            0 => Bytes::from_static(br#"{"jsonrpc":"2.0","#),
            1 => Bytes::from_static(br#""id":1,"method":"ping"}"#),
            _ => return None,
        };
        tokio::time::sleep(Duration::from_millis(15)).await;
        Some((Ok::<_, Infallible>(bytes), part + 1))
    }));
    for body in [stalled, slow] {
        assert_rejected(
            post(router.clone(), "localhost", body).await,
            StatusCode::REQUEST_TIMEOUT,
            "Request body read timed out",
        )
        .await;
    }
}

#[tokio::test(start_paused = true)]
async fn ready_empty_frames_hit_the_frame_limit_without_elapsed_time() {
    let body = Body::from_stream(stream::repeat_with(|| Ok::<_, Infallible>(Bytes::new())));
    assert_rejected(
        post(router(McpEndpointPolicy::default()), "localhost", body).await,
        StatusCode::PAYLOAD_TOO_LARGE,
        "Too many request body frames",
    )
    .await;
}

#[tokio::test]
async fn malformed_ports_are_rejected_on_configured_and_received_authorities() {
    for host in ["localhost:", "localhost:0", "localhost:65536", ":8080"] {
        let policy = McpEndpointPolicy::default();
        assert!(policy.clone().with_hosts(&[host]).is_err(), "{host}");
        assert_rejected(
            post(router(policy), host, Body::empty()).await,
            StatusCode::FORBIDDEN,
            "Authority is not allowed",
        )
        .await;
    }
}

#[test]
fn body_timeout_configuration_is_bounded() {
    for duration in [Duration::ZERO, Duration::from_secs(61)] {
        assert!(
            McpEndpointPolicy::default()
                .with_body_read_timeout(duration)
                .is_err()
        );
    }
}

#[tokio::test]
async fn native_http_replies_to_a_client_that_leaves_the_upload_open() {
    let policy = McpEndpointPolicy::default()
        .with_body_read_timeout(Duration::from_millis(50))
        .unwrap();
    let stateful = stateful_mcp_router(
        &AppHttpMountPath::new("/session-mcp").unwrap(),
        policy.clone(),
        Fixture,
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );
    let app = router(policy)
        .merge(stateful)
        .route_layer(middleware::from_fn(admit_test_request));
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let address = listener.local_addr().unwrap();
    let (shutdown, closed) = oneshot::channel();
    let server = tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = closed.await;
            })
            .await
    });

    for path in ["/mcp", "/session-mcp"] {
        let denied = send_partial_upload(address, path, false).await;
        assert!(denied.starts_with("HTTP/1.1 401 "), "{path}: {denied}");
        let stalled = send_partial_upload(address, path, true).await;
        assert!(stalled.starts_with("HTTP/1.1 408 "), "{path}: {stalled}");
        assert!(stalled.contains("cache-control: no-store"), "{path}");
        assert!(stalled.contains("Request body read timed out"), "{path}");
    }

    shutdown.send(()).unwrap();
    timeout(Duration::from_secs(5), server)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
}

async fn admit_test_request(request: Request<Body>, next: Next) -> Response {
    if request.headers().get(header::AUTHORIZATION).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    next.run(request).await
}

async fn send_partial_upload(address: SocketAddr, path: &str, authorized: bool) -> String {
    let authorization = if authorized {
        "Authorization: Bearer fixture\r\n"
    } else {
        ""
    };
    // Keep the write side open after sending one byte of the declared body.
    // An in-memory Body does not exercise Hyper's HTTP/1 incomplete-upload handling.
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\
         {authorization}Content-Type: application/json\r\n\
         Accept: application/json, text/event-stream\r\nContent-Length: 64\r\n\r\n{{"
    );
    timeout(Duration::from_secs(5), async {
        let mut socket = TcpStream::connect(address).await.unwrap();
        socket.write_all(request.as_bytes()).await.unwrap();
        let mut response = String::new();
        socket
            .take(4_096)
            .read_to_string(&mut response)
            .await
            .unwrap();
        response
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn preflight_rejects_trailers_that_cannot_be_replayed() {
    use hyper::body::Frame;
    let frames = [
        Frame::data(Bytes::from_static(
            br#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
        )),
        Frame::trailers(axum::http::HeaderMap::new()),
    ];
    let body = http_body_util::StreamBody::new(stream::iter(frames.map(Ok::<_, Infallible>)));
    assert_rejected(
        post(
            router(McpEndpointPolicy::default()),
            "localhost",
            Body::new(body),
        )
        .await,
        StatusCode::BAD_REQUEST,
        "Invalid request",
    )
    .await;
}
