// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "native")]
#![allow(clippy::unwrap_used)]

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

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
struct Fixture(Arc<AtomicUsize>);

impl ServerHandler for Fixture {
    async fn call_tool(
        &self,
        _: rmcp::model::CallToolRequestParams,
        _: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> Result<rmcp::model::CallToolResponse, rmcp::model::ErrorData> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(rmcp::model::CallToolResult::success(Vec::new()).into())
    }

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

async fn verify_stream_negotiation(router: &Router, session: &str) {
    for (accept, expected) in [
        ("application/json", StatusCode::NOT_ACCEPTABLE),
        ("text/event-stream;q=0", StatusCode::NOT_ACCEPTABLE),
        ("text/event-stream;q=1;q=1", StatusCode::NOT_ACCEPTABLE),
        ("text/event-stream-extra", StatusCode::NOT_ACCEPTABLE),
        ("application/json, TEXT/EVENT-STREAM;Q=0.25", StatusCode::OK),
    ] {
        let request = Request::get("/mcp")
            .header(header::HOST, "localhost")
            .header(header::ACCEPT, accept)
            .header("mcp-session-id", session)
            .header("mcp-protocol-version", "2025-11-25")
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), expected);
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    }
}

#[tokio::test]
async fn legacy_session_initializes_accepts_requests_and_terminates() {
    let calls = Arc::new(AtomicUsize::new(0));
    let router = stateful_mcp_router(
        &AppHttpMountPath::new("/mcp").unwrap(),
        McpEndpointPolicy::default().with_request_limit(McpRequestLimit::new(1_500_000).unwrap()),
        Fixture(calls.clone()),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );
    use reallyme_server_kit::config::{
        BindAddress, BodyLimitConfig, ConcurrencyLimitConfigField, CorsConfig, HttpServerConfig,
        RequestBodyLimitBytes, RequestTimeout, RuntimeConcurrencyLimit, TimeoutConfig,
    };
    let config = HttpServerConfig::with_concurrency_limit(
        BindAddress::new(([127, 0, 0, 1], 8080).into()).unwrap(),
        CorsConfig::no_cors(),
        TimeoutConfig::new(RequestTimeout::new(std::time::Duration::from_secs(5)).unwrap()),
        BodyLimitConfig::new(RequestBodyLimitBytes::new(1_500_000).unwrap()),
        RuntimeConcurrencyLimit::new(1, ConcurrencyLimitConfigField::HttpInFlightRequests).unwrap(),
    );
    let router = reallyme_server_kit::http::apply_standard_router_layers(router, &config);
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

    verify_stream_negotiation(&router, &session).await;
    let events = send(&router, Method::GET, Some(&session), Body::empty()).await;
    assert_eq!(events.status(), StatusCode::OK);
    assert_eq!(events.headers()[header::CONTENT_TYPE], "text/event-stream");
    assert_eq!(events.headers()[header::CACHE_CONTROL], "no-store");
    let excess = send(&router, Method::GET, Some(&session), Body::empty()).await;
    assert_eq!(excess.status(), StatusCode::SERVICE_UNAVAILABLE);
    drop(excess);
    let tool = r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"dispatch","arguments":{}}}"#;
    let busy = send(&router, Method::POST, Some(&session), Body::from(tool)).await;
    assert_eq!(busy.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = to_bytes(busy.into_body(), 32_768).await.unwrap();
    let error: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(error["id"], 3);
    assert_eq!(error["error"]["code"], -32000);
    drop(events);
    // A successful follow-up on the same session drains prior messages.
    // There must be exactly one application call across both attempts.
    let accepted = send(&router, Method::POST, Some(&session), Body::from(tool)).await;
    assert_eq!(accepted.status(), StatusCode::OK);
    let _ = to_bytes(accepted.into_body(), 32_768).await.unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    let resumed = send(&router, Method::GET, Some(&session), Body::empty()).await;
    assert_eq!(resumed.status(), StatusCode::OK);
    drop(resumed);

    let terminated = send(&router, Method::DELETE, Some(&session), Body::empty()).await;
    assert!(terminated.status().is_success());
    let expired = send(&router, Method::POST, Some(&session), Body::from(ping)).await;
    assert_eq!(expired.status(), StatusCode::NOT_FOUND);
    // Finish reading the error before opening the next request on a
    // listener with a single ordinary response slot.
    let _ = to_bytes(expired.into_body(), 32_768).await.unwrap();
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
