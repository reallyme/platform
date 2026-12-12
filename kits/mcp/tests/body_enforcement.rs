// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "native")]
#![allow(clippy::unwrap_used)]

use std::{convert::Infallible, time::Duration};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use axum::response::Response;
use bytes::Bytes;
use futures_util::stream;
use reallyme_mcp_kit::{AppHttpMountPath, McpEndpointPolicy, stateless_mcp_router};
use rmcp::ServerHandler;
use serde_json::Value;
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
