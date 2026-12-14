// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "http3")]
#![allow(clippy::unwrap_used)]

use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::http::{Method, Request, StatusCode, header};
use bytes::{Buf, Bytes};
use quinn::{Endpoint, crypto::rustls::QuicClientConfig};
use reallyme_mcp_kit::{AppHttpMountPath, McpEndpointPolicy, stateful_mcp_router};
use reallyme_server_kit::{
    config::{
        BindAddress, BodyLimitConfig, CorsConfig, Http3ServerConfig, HttpServerConfig, LogFormat,
        MetricsIdleTimeout, ObservabilityConfig, RequestBodyLimitBytes, RequestTimeout,
        ServiceEnvironment, TimeoutConfig,
    },
    health::Readiness,
    runtime::{HttpServerSpec, ListenerServerTls, ServerRuntime},
    startup::ServerName,
    task::ShutdownTimeout,
    version::BuildInfo,
};
use rmcp::{
    ServerHandler,
    model::{
        ClientJsonRpcMessage, ClientNotification, ClientRequest, InitializeRequest,
        InitializeRequestParams, InitializeResult, InitializedNotification, JsonRpcResponse,
        ProtocolVersion, RequestId, ServerConfig,
    },
    transport::streamable_http_server::{
        StreamableHttpServerConfig, session::local::LocalSessionManager,
    },
};
use rustls::{ClientConfig, RootCertStore, pki_types::PrivateKeyDer};

const VERSION: ProtocolVersion = ProtocolVersion::V_2025_11_25;

#[derive(Clone)]
struct Fixture;

impl ServerHandler for Fixture {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::default().with_protocol_version(VERSION)
    }
}

fn identities() -> (ListenerServerTls, Endpoint) {
    #[allow(deprecated, reason = "Use the explicitly enabled provider.")]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let server = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    let mut roots = RootCertStore::empty();
    roots.add(server.cert.der().clone()).unwrap();
    let tls = ListenerServerTls::new(
        provider.clone(),
        vec![server.cert.der().clone()],
        PrivateKeyDer::try_from(server.signing_key.serialize_der()).unwrap(),
    )
    .unwrap();
    let mut config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"h3".to_vec()];
    let crypto = QuicClientConfig::try_from(config).unwrap();
    let mut endpoint = Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
    endpoint.set_default_client_config(quinn::ClientConfig::new(Arc::new(crypto)));
    (tls, endpoint)
}

fn runtime(address: SocketAddr, tls: ListenerServerTls, readiness: Readiness) -> ServerRuntime {
    let router = stateful_mcp_router(
        &AppHttpMountPath::new("/mcp").unwrap(),
        McpEndpointPolicy::default(),
        Fixture,
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );
    let config = HttpServerConfig::new(
        BindAddress::new(address).unwrap(),
        CorsConfig::no_cors(),
        TimeoutConfig::new(RequestTimeout::new(Duration::from_secs(5)).unwrap()),
        BodyLimitConfig::new(RequestBodyLimitBytes::new(4096).unwrap()),
    )
    .with_http3_config(Http3ServerConfig::enable().unwrap());
    let name = ServerName::new("mcp-test").unwrap();
    let observability = ObservabilityConfig::new(
        ServiceEnvironment::Local,
        LogFormat::PlainText,
        false,
        "warn,rmcp=off".to_owned(),
        MetricsIdleTimeout::new(Duration::from_secs(60)).unwrap(),
    )
    .unwrap();
    ServerRuntime::builder()
        .server_name(name.clone())
        .observability_config(observability)
        .build_info(BuildInfo::new(name, env!("CARGO_PKG_VERSION")))
        .readiness(readiness)
        .shutdown_timeout(ShutdownTimeout::new(Duration::from_secs(2)).unwrap())
        .http_server(HttpServerSpec::new(config, router).with_server_tls(tls))
        .build()
        .unwrap()
}

fn request(method: Method, session: Option<&str>) -> Request<()> {
    let mut builder = Request::builder()
        .method(method)
        .uri("https://localhost/mcp")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .header(header::CONTENT_TYPE, "application/json")
        .header("mcp-protocol-version", VERSION.to_string());
    if let Some(session) = session {
        builder = builder.header("mcp-session-id", session);
    }
    builder.body(()).unwrap()
}

async fn session(address: SocketAddr, endpoint: Endpoint) {
    let quic = endpoint
        .connect(address, "localhost")
        .unwrap()
        .await
        .unwrap();
    let (mut driver, mut sender) = h3::client::new(h3_quinn::Connection::new(quic))
        .await
        .unwrap();
    let requests = async {
        let init = ClientJsonRpcMessage::request(
            ClientRequest::InitializeRequest(InitializeRequest::new(
                InitializeRequestParams::default().with_protocol_version(VERSION),
            )),
            RequestId::Number(1),
        );
        let mut stream = sender
            .send_request(request(Method::POST, None))
            .await
            .unwrap();
        stream
            .send_data(Bytes::from(serde_json::to_vec(&init).unwrap()))
            .await
            .unwrap();
        stream.finish().await.unwrap();
        let response = stream.recv_response().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let id = response.headers()["mcp-session-id"].to_str().unwrap();
        let mut reply = Vec::new();
        while let Some(mut data) = stream.recv_data().await.unwrap() {
            reply.extend_from_slice(&data.copy_to_bytes(data.remaining()));
        }
        let initialized = std::str::from_utf8(&reply)
            .unwrap()
            .lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .find(|data| !data.trim().is_empty())
            .unwrap();
        let response: JsonRpcResponse<InitializeResult> =
            serde_json::from_str(initialized).unwrap();
        assert_eq!(response.id, RequestId::Number(1));
        assert_eq!(response.result.protocol_version, VERSION);
        let initialized = ClientJsonRpcMessage::notification(
            ClientNotification::InitializedNotification(InitializedNotification::default()),
        );
        let mut notification = sender
            .send_request(request(Method::POST, Some(id)))
            .await
            .unwrap();
        notification
            .send_data(Bytes::from(serde_json::to_vec(&initialized).unwrap()))
            .await
            .unwrap();
        notification.finish().await.unwrap();
        assert_eq!(
            notification.recv_response().await.unwrap().status(),
            StatusCode::ACCEPTED
        );
        let mut events = sender
            .send_request(request(Method::GET, Some(id)))
            .await
            .unwrap();
        events.finish().await.unwrap();
        let response = events.recv_response().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()[header::CONTENT_TYPE],
            "text/event-stream"
        );
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        assert!(!response.headers().contains_key(header::CONNECTION));
        let mut delete = sender
            .send_request(request(Method::DELETE, Some(id)))
            .await
            .unwrap();
        delete.finish().await.unwrap();
        assert!(delete.recv_response().await.unwrap().status().is_success());
    };
    tokio::select! {
        _ = driver.wait_idle() => unreachable!("client closed before session ended"),
        () = requests => {}
    }
}

// The runtime owns both binds. Reserve the same port in both namespaces
// until the client endpoint is bound and the runtime is ready to start.
fn reserve_port() -> std::io::Result<(std::net::TcpListener, std::net::UdpSocket)> {
    const MAX_BIND_ATTEMPTS: usize = 16;
    for _ in 0..MAX_BIND_ATTEMPTS {
        let tcp = std::net::TcpListener::bind("127.0.0.1:0")?;
        match std::net::UdpSocket::bind(tcp.local_addr()?) {
            Ok(udp) => return Ok((tcp, udp)),
            Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => continue,
            Err(error) => return Err(error),
        }
    }
    Err(std::io::ErrorKind::AddrInUse.into())
}

#[tokio::test]
async fn stateful_mcp_uses_native_http3_with_an_open_event_stream() {
    let sockets = reserve_port().unwrap();
    let address = sockets.0.local_addr().unwrap();
    let (tls, endpoint) = identities();
    let readiness = Readiness::new();
    let server = runtime(address, tls, readiness.clone());
    let client = async {
        let mut watcher = readiness.watch();
        while !readiness.is_ready() {
            watcher.changed().await.unwrap();
        }
        session(address, endpoint).await;
    };
    drop(sockets);
    tokio::select! {
        result = server.run() => unreachable!("listener ended before session {result:?}"),
        result = tokio::time::timeout(Duration::from_secs(10), client) => result.unwrap(),
    }
}
