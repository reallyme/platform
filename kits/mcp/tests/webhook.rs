// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "webhook")]
#![allow(clippy::unwrap_used)]

use axum::{
    body::{Body, to_bytes},
    http::{Request, Response},
};
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{server::conn::http1, service::service_fn};
use hyper_util::rt::TokioIo;
use reallyme_mcp_kit::{
    AppHttpMountPath, McpEndpointPolicy, stateless_mcp_router,
    webhook::{JsonWebhookEndpoint, WebhookEncoding, WebhookEndpoint},
};
use rmcp::{
    RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorData,
        ProtocolVersion, ServerCapabilities, ServerConfig,
    },
    service::RequestContext,
};
use rustls::{RootCertStore, pki_types::PrivateKeyDer, server::WebPkiClientVerifier};
use std::{convert::Infallible, net::Ipv4Addr, sync::Arc, time::Duration};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;
use tower::ServiceExt;
use zeroize::Zeroizing;

const CALLBACK: &str = "/test.v1.Events/OnEvent";

const JSON_PATH: &str = "/notifications/stock";

#[derive(Clone)]
enum Tool {
    Connect(WebhookEndpoint),
    Json(JsonWebhookEndpoint),
}

impl ServerHandler for Tool {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_protocol_version(ProtocolVersion::V_2025_11_25)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        assert_eq!(request.name, "deliver");
        let payload = Zeroizing::new(b"{}".to_vec());
        match self {
            Self::Connect(endpoint) => {
                let ack = endpoint
                    .deliver(CALLBACK, WebhookEncoding::Json, payload)
                    .await
                    .unwrap();
                assert_eq!(&ack[..], b"{}");
            }
            Self::Json(endpoint) => {
                let status = endpoint.deliver(payload).await.unwrap();
                assert_eq!(status, 204);
            }
        }
        Ok(CallToolResult::success(vec![ContentBlock::text("delivered")]).into())
    }
}

#[tokio::test]
async fn native_tool_delivers_through_host_provisioned_endpoint() {
    exercise_tool(CALLBACK, Tool::Connect).await;
}

#[tokio::test]
async fn native_tool_accepts_a_json_receiver_without_rpc_framing() {
    exercise_tool(JSON_PATH, |endpoint| {
        Tool::Json(JsonWebhookEndpoint::new(endpoint, JSON_PATH).unwrap())
    })
    .await;
}

async fn exercise_tool(path: &'static str, configure: impl FnOnce(WebhookEndpoint) -> Tool) {
    #[allow(
        deprecated,
        reason = "Use the provider enabled by the webhook feature."
    )]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let receiver = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    let client = rcgen::generate_simple_self_signed(vec!["tool.test".to_owned()]).unwrap();
    let mut server_roots = RootCertStore::empty();
    server_roots.add(receiver.cert.der().clone()).unwrap();
    let mut sender_roots = RootCertStore::empty();
    sender_roots.add(client.cert.der().clone()).unwrap();
    let verifier =
        WebPkiClientVerifier::builder_with_provider(Arc::new(sender_roots), provider.clone())
            .build()
            .unwrap();
    let config = rustls::ServerConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_client_cert_verifier(verifier)
        .with_single_cert(
            vec![receiver.cert.der().clone()],
            PrivateKeyDer::try_from(receiver.signing_key.serialize_der()).unwrap(),
        )
        .unwrap();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let endpoint = WebhookEndpoint::new(
        listener.local_addr().unwrap(),
        "localhost".try_into().unwrap(),
        provider,
        server_roots,
        vec![client.cert.der().clone()],
        PrivateKeyDer::try_from(client.signing_key.serialize_der()).unwrap(),
    )
    .unwrap();
    let receive = async {
        let (tcp, _) = listener.accept().await.unwrap();
        let socket = TlsAcceptor::from(Arc::new(config))
            .accept(tcp)
            .await
            .unwrap();
        assert_eq!(
            socket.get_ref().1.peer_certificates().unwrap()[0],
            *client.cert.der()
        );
        let service = service_fn(move |request: Request<hyper::body::Incoming>| async move {
            assert_eq!(request.uri().path(), path);
            assert_eq!(
                request.headers().contains_key("connect-protocol-version"),
                path == CALLBACK
            );
            assert_eq!(
                request.into_body().collect().await.unwrap().to_bytes(),
                "{}"
            );
            if path == JSON_PATH {
                return Ok(Response::builder()
                    .status(204)
                    .body(Full::new(Bytes::new()))
                    .unwrap());
            }
            Ok::<_, Infallible>(
                Response::builder()
                    .header("content-type", "application/json")
                    .body(Full::new(Bytes::from_static(b"{}")))
                    .unwrap(),
            )
        });
        http1::Builder::new()
            .serve_connection(TokioIo::new(socket), service)
            .await
            .unwrap();
    };
    call_tool(configure(endpoint), receive).await;
}

async fn call_tool(tool: Tool, receive: impl Future<Output = ()>) {
    let router = stateless_mcp_router(
        &AppHttpMountPath::new("/mcp").unwrap(),
        McpEndpointPolicy::default(),
        tool,
    );
    let request = Request::post("/mcp")
        .header("host","localhost")
        .header("content-type","application/json")
        .header("accept","application/json, text/event-stream")
        .header("mcp-protocol-version","2025-11-25")
        .body(Body::from(r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"deliver","arguments":{}}}"#))
        .unwrap();
    let (result, ()) = tokio::time::timeout(Duration::from_secs(8), async {
        tokio::join!(router.oneshot(request), receive)
    })
    .await
    .unwrap();
    let response = result.unwrap();
    assert_eq!(response.status(), 200);
    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["result"]["content"][0]["text"], "delivered");
}
