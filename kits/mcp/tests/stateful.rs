// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "native")]
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::{Method, StatusCode, header};
use reallyme_mcp_kit::{AppHttpMountPath, McpEndpointPolicy, McpRequestLimit, stateful_mcp_router};
use rmcp::ServerHandler;
use rmcp::model::{ProtocolVersion, ServerConfig};
use rmcp::transport::streamable_http_server::StreamableHttpServerConfig;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use tower::ServiceExt;

#[derive(Clone)]
struct Fixture;

impl ServerHandler for Fixture {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::default().with_protocol_version(ProtocolVersion::V_2025_11_25)
    }
}

async fn send(
    router: &Router,
    method: Method,
    session: Option<&str>,
    body: Body,
) -> axum::response::Response {
    let mut request = Request::builder()
        .method(method)
        .uri("/mcp")
        .header(header::HOST, "localhost")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .header(header::CONTENT_TYPE, "application/json")
        .header("mcp-protocol-version", "2025-11-25");
    if let Some(session) = session {
        request = request.header("mcp-session-id", session);
    }
    router
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn legacy_session_initializes_accepts_requests_and_terminates() {
    let router = stateful_mcp_router(
        &AppHttpMountPath::new("/mcp").unwrap(),
        McpEndpointPolicy::default().with_request_limit(McpRequestLimit::new(1_500_000).unwrap()),
        Fixture,
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );
    let handshake = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"fixture","version":"1"}}}"#;
    let initialized = send(&router, Method::POST, None, Body::from(handshake)).await;
    assert_eq!(initialized.status(), StatusCode::OK);
    let session = initialized.headers()["mcp-session-id"]
        .to_str()
        .unwrap()
        .to_owned();
    let body = to_bytes(initialized.into_body(), 32_768).await.unwrap();
    assert!(std::str::from_utf8(&body).unwrap().contains("2025-11-25"));

    let notification = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    let accepted = send(
        &router,
        Method::POST,
        Some(&session),
        Body::from(notification),
    )
    .await;
    assert_eq!(accepted.status(), StatusCode::ACCEPTED);

    let ping = r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#;
    let mut padded = ping.as_bytes().to_vec();
    padded.resize(1_400_000, b' ');
    let alive = send(&router, Method::POST, Some(&session), Body::from(padded)).await;
    assert_eq!(alive.status(), StatusCode::OK);
    let body = to_bytes(alive.into_body(), 32_768).await.unwrap();
    assert!(std::str::from_utf8(&body).unwrap().contains("\"id\":2"));

    let events = send(&router, Method::GET, Some(&session), Body::empty()).await;
    assert_eq!(events.status(), StatusCode::OK);
    assert_eq!(events.headers()[header::CONTENT_TYPE], "text/event-stream");
    assert_eq!(events.headers()[header::CACHE_CONTROL], "no-store");
    drop(events);

    let terminated = send(&router, Method::DELETE, Some(&session), Body::empty()).await;
    assert!(terminated.status().is_success());
    let expired = send(&router, Method::POST, Some(&session), Body::from(ping)).await;
    assert_eq!(expired.status(), StatusCode::NOT_FOUND);
    let expired_stream = send(&router, Method::GET, Some(&session), Body::empty()).await;
    assert_eq!(expired_stream.status(), StatusCode::NOT_FOUND);
}

#[test]
fn endpoint_policy_rejects_invalid_deployment_values() {
    assert!(McpRequestLimit::new(0).is_err());
    assert!(McpRequestLimit::new(u32::MAX).is_err());
    assert!(McpEndpointPolicy::default().with_hosts(&[]).is_err());
    assert!(
        McpEndpointPolicy::default()
            .with_hosts(&["https://mcp.example"])
            .is_err()
    );
    assert!(
        McpEndpointPolicy::default()
            .with_origins(&["https://mcp.example/path"])
            .is_err()
    );
}
