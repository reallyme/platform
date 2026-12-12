// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "native")]
#![allow(clippy::unwrap_used)]

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use axum::{
    body::{Body, to_bytes},
    extract::Request,
    http::{Method, StatusCode, header, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use bytes::Bytes;
use futures_util::{StreamExt, stream};
use reallyme_mcp_kit::{AppHttpMountPath, McpEndpointPolicy, stateless_mcp_router};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorData, JsonObject,
    ListToolsResult, PaginatedRequestParams, ProtocolVersion, ServerCapabilities, ServerConfig,
    Tool,
};
use rmcp::service::RequestContext;
use rmcp::{RoleServer, ServerHandler};
use serde::Deserialize;
use serde_json::{Value, json};
use tower::ServiceExt;

#[derive(Clone)]
struct Authorized;

async fn authenticate(mut request: Request, next: Next) -> Response {
    if !request.headers().contains_key(header::AUTHORIZATION) {
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
        )
            .into_response();
    }
    request.extensions_mut().insert(Authorized);
    next.run(request).await
}

fn admitted(parts: &Parts) -> bool {
    parts.extensions.get::<Authorized>().is_some()
}

fn invalid_digest() -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text("INVALID_IDENTITY_REQUEST")])
}

#[derive(Clone)]
struct Fixture(Arc<AtomicUsize>);

impl ServerHandler for Fixture {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_protocol_version(ProtocolVersion::V_2025_11_25)
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        assert!(context.extensions.get::<Parts>().is_some_and(admitted));
        let schema = JsonObject::from_iter([
            ("type".to_owned(), json!("object")),
            (
                "properties".to_owned(),
                json!({ "expectedContractSha256": { "type": "string" } }),
            ),
            ("additionalProperties".to_owned(), json!(false)),
        ]);
        Ok(ListToolsResult::with_all_items(vec![Tool::new(
            "get_capabilities",
            "Conformance fixture",
            Arc::new(schema),
        )]))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        assert!(context.extensions.get::<Parts>().is_some_and(admitted));
        let is_invalid = request.arguments.as_ref().is_some_and(|args| {
            args.iter()
                .any(|(key, value)| key != "expectedContractSha256" || !value.is_string())
        });
        if is_invalid {
            return Ok(invalid_digest().into());
        }
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(CallToolResult::success(vec![ContentBlock::text("ok")]).into())
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    name: String,
    status: u16,
    body: Option<String>,
    code: Option<i32>,
    method: Option<String>,
    origin: Option<String>,
    accept: Option<String>,
    content_type: Option<String>,
    pad_to: Option<usize>,
    version: Option<String>,
    #[serde(default)]
    unauthorized: bool,
    #[serde(default)]
    typed: bool,
    #[serde(default)]
    calls: usize,
}

#[tokio::test]
async fn shared_stateless_conformance() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../conformance/stateless.json")).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let policy = McpEndpointPolicy::default()
        .with_origins(&["https://console.example"])
        .unwrap()
        .with_invalid_tool_arguments(|parts, name| {
            (admitted(parts) && name == "get_capabilities").then(invalid_digest)
        });
    let router = stateless_mcp_router(
        &AppHttpMountPath::new("/mcp").unwrap(),
        policy,
        Fixture(Arc::clone(&calls)),
    )
    .route_layer(middleware::from_fn(authenticate));
    for case in cases {
        let mut payload = case.body.unwrap_or_default().into_bytes();
        if let Some(size) = case.pad_to {
            payload.resize(size, b' ');
        }
        let mut request = Request::builder()
            .uri("/mcp")
            .method(case.method.as_deref().unwrap_or(Method::POST.as_str()))
            .header(header::HOST, "localhost")
            .header(
                header::CONTENT_TYPE,
                case.content_type.as_deref().unwrap_or("application/json"),
            )
            .header(
                header::ACCEPT,
                case.accept
                    .as_deref()
                    .unwrap_or("application/json, text/event-stream"),
            )
            .header(
                "mcp-protocol-version",
                case.version.as_deref().unwrap_or("2025-11-25"),
            );
        if !case.unauthorized {
            request = request.header(header::AUTHORIZATION, "Bearer conformance");
        }
        if let Some(origin) = case.origin {
            request = request.header(header::ORIGIN, origin);
        }
        let reads = Arc::new(AtomicUsize::new(0));
        let read_count = Arc::clone(&reads);
        let frames = payload
            .chunks(256)
            .map(Bytes::copy_from_slice)
            .collect::<Vec<_>>();
        let body = Body::from_stream(stream::iter(frames).map(move |frame| {
            read_count.fetch_add(1, Ordering::Relaxed);
            Ok::<_, std::convert::Infallible>(frame)
        }));
        calls.store(0, Ordering::Relaxed);
        let response = router
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), case.status, "{}", case.name);
        assert_eq!(calls.load(Ordering::Relaxed), case.calls, "{}", case.name);
        if case.unauthorized {
            assert_eq!(reads.load(Ordering::Relaxed), 0, "{}", case.name);
            assert_eq!(response.headers()[header::WWW_AUTHENTICATE], "Bearer");
        } else {
            assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        }
        if response.status() == StatusCode::METHOD_NOT_ALLOWED {
            assert_eq!(response.headers()[header::ALLOW], "POST");
        }
        let body = to_bytes(response.into_body(), 32_768).await.unwrap();
        if case.status == 202 {
            assert!(body.is_empty(), "{}", case.name);
        }
        if let Some(code) = case.code {
            let body: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(body["error"]["code"], code, "{}: {body}", case.name);
        }
        if case.typed {
            let body: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(body["id"], 1, "{}", case.name);
            assert_eq!(body["result"]["isError"], true, "{}: {body}", case.name);
            assert_eq!(
                body["result"]["content"][0]["text"],
                "INVALID_IDENTITY_REQUEST"
            );
        }
    }
}

#[tokio::test]
async fn native_keeps_rmcps_sessionless_discovery_revision() {
    use rmcp::model::{
        ClientCapabilities, ClientRequest, DiscoverRequest, DiscoverRequestParams, Implementation,
        JsonRpcRequest, RequestId, RequestMetaObject,
    };

    let mut discover = DiscoverRequest::new(DiscoverRequestParams::default());
    discover
        .extensions
        .insert(RequestMetaObject::with_client_context(
            ProtocolVersion::V_2026_07_28,
            Implementation::new("native-fixture", "1"),
            ClientCapabilities::default(),
        ));
    let frame = JsonRpcRequest::new(
        RequestId::Number(1),
        ClientRequest::DiscoverRequest(discover),
    );
    let request = Request::post("/mcp")
        .header(header::HOST, "localhost")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .header("mcp-protocol-version", "2026-07-28")
        .header("mcp-method", "server/discover")
        .body(Body::from(serde_json::to_vec(&frame).unwrap()))
        .unwrap();
    let router = stateless_mcp_router(
        &AppHttpMountPath::new("/mcp").unwrap(),
        McpEndpointPolicy::default(),
        Fixture(Arc::new(AtomicUsize::new(0))),
    );
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 32_768).await.unwrap();
    let reply: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(status, 200, "{reply}");
    assert!(
        reply["result"]["supportedVersions"]
            .as_array()
            .unwrap()
            .contains(&json!("2026-07-28"))
    );
}
