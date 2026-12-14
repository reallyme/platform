// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, Version, header},
    routing::{get, post},
};
use bytes::{Buf, Bytes};
use hyper::client::conn::http2;
use hyper_util::rt::{TokioExecutor, TokioIo};
use platform_transport_conformance::generated::rpc::{
    TRANSPORT_CHECK_RPC_PATH as CHECK, TRANSPORT_ECHO_RPC_PATH as ECHO,
};
use quinn::{Endpoint, crypto::rustls::QuicClientConfig};
use rustls::{ClientConfig, RootCertStore, pki_types::PrivateKeyDer};
use tokio::{
    net::{TcpListener, TcpStream},
    time::timeout,
};
use tokio_rustls::TlsConnector;

use super::{HttpServePolicy, connect_streaming, serve_http};
use crate::{
    config::{
        BindAddress, BodyLimitConfig, CorsConfig, Http3ServerConfig, HttpServerConfig,
        RequestBodyLimitBytes, RequestTimeout, TimeoutConfig,
    },
    http::apply_standard_router_layers,
    runtime::{
        HttpServerSpec, ListenerServerTls, RuntimeListenerCompositionErrorReason,
        ServerRuntimeError, VerifiedClientCertificate, http2_fixture::identities,
    },
    shutdown::{ShutdownPolicy, ShutdownReason},
    task::ShutdownController,
};

const LIMIT: Duration = Duration::from_secs(8);
type Sender = h3::client::SendRequest<h3_quinn::OpenStreams, Bytes>;
type Stream = h3::client::RequestStream<h3_quinn::BidiStream<Bytes>, Bytes>;

fn config(address: SocketAddr) -> HttpServerConfig {
    HttpServerConfig::new(
        BindAddress::new(address).unwrap(),
        CorsConfig::no_cors(),
        TimeoutConfig::new(RequestTimeout::new(Duration::from_secs(3)).unwrap()),
        BodyLimitConfig::new(RequestBodyLimitBytes::new(4096).unwrap()),
    )
    .with_http3_config(Http3ServerConfig::enable().unwrap())
}

fn policy(spec: &HttpServerSpec) -> HttpServePolicy {
    HttpServePolicy::from_config(
        spec,
        Duration::from_secs(2),
        Duration::from_secs(1),
        ShutdownPolicy::graceful(),
    )
}

fn public_tls() -> (ListenerServerTls, ClientConfig) {
    #[allow(deprecated, reason = "Use the explicitly enabled provider.")]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    public_tls_with_provider(provider)
}

fn public_tls_with_provider(
    provider: Arc<rustls::crypto::CryptoProvider>,
) -> (ListenerServerTls, ClientConfig) {
    let server = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    let mut roots = RootCertStore::empty();
    roots.add(server.cert.der().clone()).unwrap();
    let tls = ListenerServerTls::new(
        provider.clone(),
        vec![server.cert.der().clone()],
        PrivateKeyDer::try_from(server.signing_key.serialize_der()).unwrap(),
    )
    .unwrap();
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    (tls, config)
}

fn endpoint(config: ClientConfig) -> Endpoint {
    endpoint_with_transport(config, quinn::TransportConfig::default())
}

fn endpoint_with_transport(
    mut config: ClientConfig,
    transport: quinn::TransportConfig,
) -> Endpoint {
    config.alpn_protocols = vec![b"h3".to_vec()];
    let mut endpoint = Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
    let crypto = QuicClientConfig::try_from(config).unwrap();
    let mut client = quinn::ClientConfig::new(Arc::new(crypto));
    client.transport_config(Arc::new(transport));
    endpoint.set_default_client_config(client);
    endpoint
}

async fn client(address: SocketAddr, config: ClientConfig, requests: impl AsyncFnOnce(Sender)) {
    client_on(address, endpoint(config), requests).await;
}

async fn client_on(address: SocketAddr, endpoint: Endpoint, requests: impl AsyncFnOnce(Sender)) {
    let quic = endpoint
        .connect(address, "localhost")
        .unwrap()
        .await
        .unwrap();
    let (mut driver, sender) = h3::client::new(h3_quinn::Connection::new(quic))
        .await
        .unwrap();
    tokio::select! {
        biased;
        () = requests(sender) => {},
        error = driver.wait_idle() => panic!("unexpected HTTP/3 close {error:?}"),
    }
}

struct SocketPair {
    tcp: TcpListener,
    udp: std::net::UdpSocket,
}

// TCP and UDP have separate ephemeral port allocators. Reserve both before
// constructing client endpoints, including in concurrently running tests.
async fn bind_pair() -> (SocketPair, SocketAddr) {
    for _ in 0..16 {
        let tcp = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = tcp.local_addr().unwrap();
        match std::net::UdpSocket::bind(address) {
            Ok(udp) => return (SocketPair { tcp, udp }, address),
            Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => continue,
            Err(error) => panic!("unexpected loopback UDP error {error:?}"),
        }
    }
    panic!("cannot reserve a shared loopback port")
}

impl SocketPair {
    fn prepare(self, spec: &HttpServerSpec) -> (TcpListener, HttpServePolicy) {
        let policy = policy(spec)
            .bind_http3_with(&self.tcp, spec, |config, address| {
                assert_eq!(self.udp.local_addr()?, address);
                Endpoint::new(
                    quinn::EndpointConfig::default(),
                    Some(config),
                    self.udp,
                    Arc::new(quinn::TokioRuntime),
                )
            })
            .unwrap();
        (self.tcp, policy)
    }
}

async fn run(
    sockets: SocketPair,
    spec: HttpServerSpec,
    router: Router,
    request: impl Future<Output = ()>,
) {
    let controller = ShutdownController::new();
    let (tcp, policy) = sockets.prepare(&spec);
    let server = serve_http(tcp, router, policy, controller.token());
    tokio::pin!(server);
    tokio::select! {
        result = &mut server => panic!("listener exited early {result:?}"),
        result = timeout(LIMIT, request) => result.unwrap(),
    }
    controller.begin_shutdown(ShutdownReason::Sigterm);
    timeout(LIMIT, server).await.unwrap().unwrap();
}

async fn read(stream: &mut Stream, expected: &[u8]) {
    let mut data = Vec::new();
    while data.len() < expected.len() {
        let mut chunk = stream.recv_data().await.unwrap().unwrap();
        data.extend_from_slice(&chunk.copy_to_bytes(chunk.remaining()));
    }
    assert_eq!(data, expected);
}

fn rpc(path: &str, media: &str) -> Request<()> {
    Request::post(format!("https://localhost{path}"))
        .header(header::CONTENT_TYPE, media)
        .header("connect-protocol-version", "1")
        .body(())
        .unwrap()
}

async fn fallback(address: SocketAddr, connector: TlsConnector) {
    let tcp = TcpStream::connect(address).await.unwrap();
    let socket = connector
        .connect("localhost".try_into().unwrap(), tcp)
        .await
        .unwrap();
    assert_eq!(socket.get_ref().1.alpn_protocol(), Some(&b"h2"[..]));
    let (mut sender, driver) = http2::handshake(TokioExecutor::new(), TokioIo::new(socket))
        .await
        .unwrap();
    let request =
        rpc(CHECK, "application/proto").map(|()| Body::from(connect_streaming::check_request()));
    tokio::select! {
        _ = driver => panic!("HTTP/2 driver stopped"),
        () = async {
            let response = sender.send_request(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers()[header::ALT_SVC], format!("h3=\":{}\"; ma=300", address.port()));
            // The HTTP/3 subscription still owns the only stream permit.
            let extra = rpc(ECHO, "application/connect+proto")
                .map(|()| Body::from(connect_streaming::echo_message(1)));
            let busy = sender.send_request(extra).await.unwrap();
            assert_eq!(busy.status(), StatusCode::SERVICE_UNAVAILABLE);
        } => {}
    }
}

#[tokio::test]
async fn mtls_connect_duplex_is_live_during_unary_and_tcp_fallback() {
    let (sockets, address) = bind_pair().await;
    let (tls, connector, leaf) = identities();
    let spec = HttpServerSpec::new(config(address), Router::new())
        .with_mutual_tls(tls)
        .with_server_tls(public_tls().0);
    let router = connect_streaming::router(address).layer(axum::middleware::from_fn(
        move |request: Request<Body>, next: axum::middleware::Next| {
            let leaf = leaf.clone();
            async move {
                assert_eq!(
                    request
                        .extensions()
                        .get::<VerifiedClientCertificate>()
                        .unwrap()
                        .leaf(),
                    &leaf
                );
                next.run(request).await
            }
        },
    ));
    let requests = client(
        address,
        connector.config().as_ref().clone(),
        async move |mut sender| {
            let echo = || rpc(ECHO, "application/connect+proto");
            let mut stream = sender.send_request(echo()).await.unwrap();
            let message = connect_streaming::echo_message(1);
            stream.send_data(message.clone()).await.unwrap();
            let response = stream.recv_response().await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            read(&mut stream, &message).await;

            let mut busy = sender.send_request(echo()).await.unwrap();
            busy.finish().await.unwrap();
            assert_eq!(
                busy.recv_response().await.unwrap().status(),
                StatusCode::SERVICE_UNAVAILABLE
            );
            let mut check = sender
                .send_request(rpc(CHECK, "application/proto"))
                .await
                .unwrap();
            check
                .send_data(connect_streaming::check_request())
                .await
                .unwrap();
            check.finish().await.unwrap();
            assert_eq!(
                check.recv_response().await.unwrap().status(),
                StatusCode::OK
            );
            let mut reply = Vec::new();
            while let Some(mut chunk) = check.recv_data().await.unwrap() {
                reply.extend_from_slice(&chunk.copy_to_bytes(chunk.remaining()));
            }
            connect_streaming::assert_serving(&reply);
            fallback(address, connector).await;
            let message = connect_streaming::echo_message(2);
            stream.send_data(message.clone()).await.unwrap();
            read(&mut stream, &message).await;
            stream.finish().await.unwrap();
            let mut end = Vec::new();
            while let Some(mut chunk) = stream.recv_data().await.unwrap() {
                end.extend_from_slice(&chunk.copy_to_bytes(chunk.remaining()));
            }
            connect_streaming::assert_finished(&end);
        },
    );
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn server_tls_routes_http_and_isolates_invalid_streams() {
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let config = config(address);
    let router = Router::new()
        .route(
            "/",
            get(|request: Request<Body>| async move {
                assert_eq!(request.version(), Version::HTTP_3);
                assert!(
                    request
                        .extensions()
                        .get::<VerifiedClientCertificate>()
                        .is_none()
                );
                assert!(
                    request
                        .extensions()
                        .get::<ConnectInfo<SocketAddr>>()
                        .is_some()
                );
                "hello"
            }),
        )
        .route("/echo", post(|body: Bytes| async move { body }));
    let router = apply_standard_router_layers(router, &config);
    let spec = HttpServerSpec::new(config, Router::new()).with_server_tls(tls);
    let requests = client(address, client_config, async |mut sender| {
        for (field, value) in [
            ("connection", "close"),
            ("content-length", "1"),
            ("content-length", "x"),
        ] {
            let req = Request::post("https://localhost/echo")
                .header(field, value)
                .body(())
                .unwrap();
            let mut stream = sender.send_request(req).await.unwrap();
            stream.finish().await.unwrap();
            assert!(stream.recv_response().await.is_err());
        }
        let req = Request::post("https://localhost/echo").body(()).unwrap();
        let mut stream = sender.send_request(req).await.unwrap();
        stream.send_data(Bytes::from(vec![42; 4097])).await.unwrap();
        stream.finish().await.unwrap();
        assert_eq!(
            stream.recv_response().await.unwrap().status(),
            StatusCode::PAYLOAD_TOO_LARGE
        );
        let req = Request::get("https://localhost/").body(()).unwrap();
        let mut stream = sender.send_request(req).await.unwrap();
        stream.finish().await.unwrap();
        let response = stream.recv_response().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(!response.headers().contains_key(header::ALT_SVC));
        read(&mut stream, b"hello").await;
    });
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn http3_cannot_start_without_identity_or_udp_port() {
    let (
        SocketPair {
            tcp,
            udp: _occupied,
        },
        address,
    ) = bind_pair().await;
    let spec = HttpServerSpec::new(config(address), Router::new());
    assert!(spec.missing_http3_tls());
    assert!(matches!(
        policy(&spec).bind_http3(&tcp, &spec),
        Err(ServerRuntimeError::ListenerComposition {
            reason: RuntimeListenerCompositionErrorReason::UnenforcedAuthPolicy,
        })
    ));
    // A valid TLS identity can still lack QUIC's mandatory initial cipher.
    // Reject that configuration before attempting to bind the occupied port.
    #[allow(deprecated, reason = "Use the explicitly enabled provider.")]
    let mut provider = rustls::crypto::ring::default_provider();
    provider
        .cipher_suites
        .retain(|suite| suite.suite() != rustls::CipherSuite::TLS13_AES_128_GCM_SHA256);
    let (tls, _) = public_tls_with_provider(Arc::new(provider));
    let unsupported = HttpServerSpec::new(config(address), Router::new()).with_server_tls(tls);
    assert!(matches!(
        policy(&unsupported).bind_http3(&tcp, &unsupported),
        Err(ServerRuntimeError::ListenerComposition {
            reason: RuntimeListenerCompositionErrorReason::UnenforcedAuthPolicy,
        })
    ));

    let spec = spec.with_server_tls(public_tls().0);
    assert!(matches!(
        policy(&spec).bind_http3(&tcp, &spec),
        Err(ServerRuntimeError::ListenerBind { .. })
    ));
}

#[tokio::test]
async fn quic_connection_uses_same_capacity_as_tcp() {
    use crate::config::ConnectionLimitConfig;
    let (sockets, address) = bind_pair().await;
    let (tls, config_client) = public_tls();
    let connector = TlsConnector::from(Arc::new(config_client.clone()));
    let limits = ConnectionLimitConfig::new(1, 1).unwrap();
    let spec = HttpServerSpec::new(
        config(address).with_connection_limits(limits),
        Router::new(),
    )
    .with_server_tls(tls);
    let router = Router::new().route("/", get(|| async { "ok" }));
    let requests = client(address, config_client, async move |mut sender| {
        let mut stream = sender
            .send_request(Request::get("https://localhost/").body(()).unwrap())
            .await
            .unwrap();
        stream.finish().await.unwrap();
        assert_eq!(
            stream.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        let tcp = TcpStream::connect(address).await.unwrap();
        let handshake = connector
            .connect("localhost".try_into().unwrap(), tcp)
            .await;
        assert!(handshake.is_err());
        read(&mut stream, b"ok").await;
    });
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn mutual_tls_denies_anonymous_clients_on_both_transports() {
    let (sockets, address) = bind_pair().await;
    let (tls, connector, _) = identities();
    let spec = HttpServerSpec::new(config(address), Router::new()).with_mutual_tls(tls);
    let mut anonymous = connector.config().as_ref().clone();
    anonymous.client_auth_cert_resolver = public_tls().1.client_auth_cert_resolver;
    let requests = async {
        let connector = TlsConnector::from(Arc::new(anonymous.clone()));
        let socket = TcpStream::connect(address).await.unwrap();
        if let Ok(mut tls) = connector
            .connect("localhost".try_into().unwrap(), socket)
            .await
        {
            use tokio::io::AsyncReadExt;
            let mut byte = [0];
            assert!(!matches!(tls.read(&mut byte).await, Ok(1)));
        }
        let endpoint = endpoint(anonymous);
        if let Ok(connection) = endpoint.connect(address, "localhost").unwrap().await {
            // TLS 1.3 clients can observe handshake completion before the
            // server verifies the client's final flight.
            assert!(matches!(
                connection.closed().await,
                quinn::ConnectionError::ConnectionClosed(_)
            ));
        }
    };
    run(sockets, spec, Router::new(), requests).await;
}

#[tokio::test]
async fn shutdown_drains_an_in_flight_ordinary_response() {
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let config = config(address);
    let router = Router::new().route(
        "/",
        get(|request: Request<Body>| async move {
            let mut signal = request
                .extensions()
                .get::<crate::streaming::StreamShutdown>()
                .unwrap()
                .clone();
            let chunks = futures_util::stream::once(async move {
                signal.0.cancelled().await;
                Ok::<_, std::convert::Infallible>(Bytes::from_static(b"drained"))
            });
            Body::from_stream(chunks)
        }),
    );
    let router = apply_standard_router_layers(router, &config);
    let spec = HttpServerSpec::new(config, Router::new()).with_server_tls(tls);
    let controller = ShutdownController::new();
    let (tcp, policy) = sockets.prepare(&spec);
    let server = serve_http(tcp, router, policy, controller.token());
    let requests = client(address, client_config, async |mut sender| {
        let mut stream = sender
            .send_request(Request::get("https://localhost/").body(()).unwrap())
            .await
            .unwrap();
        stream.finish().await.unwrap();
        assert_eq!(
            stream.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        controller.begin_shutdown(ShutdownReason::Sigterm);
        read(&mut stream, b"drained").await;
        assert!(stream.recv_data().await.unwrap().is_none());
    });
    timeout(LIMIT, async {
        let (result, ()) = tokio::join!(server, requests);
        result.unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn http3_preserves_trailers_and_suppresses_head_data() {
    use axum::http::HeaderMap;
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let config = config(address);
    let router = Router::new()
        .route("/", get(|| async { "representation" }))
        .route("/echo", post(|body: Body| async move { body }));
    let router = apply_standard_router_layers(router, &config);
    let spec = HttpServerSpec::new(config, Router::new()).with_server_tls(tls);
    let requests = client(address, client_config, async |mut sender| {
        let req = Request::head("https://localhost/").body(()).unwrap();
        let mut head = sender.send_request(req).await.unwrap();
        head.finish().await.unwrap();
        let response = head.recv_response().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(head.recv_data().await.unwrap().is_none());

        let req = Request::post("https://localhost/echo")
            .header(header::CONTENT_LENGTH, "3")
            .body(())
            .unwrap();
        let mut stream = sender.send_request(req).await.unwrap();
        stream.send_data(Bytes::from_static(b"abc")).await.unwrap();
        let mut trailers = HeaderMap::new();
        trailers.insert("x-finished", "yes".parse().unwrap());
        stream.send_trailers(trailers).await.unwrap();
        stream.finish().await.unwrap();
        assert_eq!(
            stream.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        read(&mut stream, b"abc").await;
        assert!(stream.recv_data().await.unwrap().is_none());
        assert_eq!(
            stream.recv_trailers().await.unwrap().unwrap()["x-finished"],
            "yes"
        );
    });
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn cancelling_quiet_stream_releases_producer_without_closing_connection() {
    use tokio::sync::mpsc;
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let config = config(address);
    let (started, mut subscriptions) = mpsc::channel(1);
    let router = Router::new()
        .route(
            "/events",
            get(move || async move {
                let (producer, receiver) =
                    mpsc::channel::<Result<Bytes, std::convert::Infallible>>(1);
                started.send(producer).await.unwrap();
                let stream = futures_util::stream::unfold(receiver, |mut input| async move {
                    input.recv().await.map(|item| (item, input))
                });
                (
                    [(header::CONTENT_TYPE, "text/event-stream")],
                    Body::from_stream(stream),
                )
            }),
        )
        .route("/", get(|| async { "ok" }));
    let router = apply_standard_router_layers(router, &config);
    let spec = HttpServerSpec::new(config, Router::new()).with_server_tls(tls);
    let requests = client(address, client_config, async move |mut sender| {
        let mut events = sender
            .send_request(Request::get("https://localhost/events").body(()).unwrap())
            .await
            .unwrap();
        events.finish().await.unwrap();
        assert_eq!(
            events.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        let producer = subscriptions.recv().await.unwrap();
        assert!(!producer.is_closed());
        events.stop_sending(h3::error::Code::H3_REQUEST_CANCELLED);
        timeout(Duration::from_secs(1), producer.closed())
            .await
            .unwrap();
        let mut check = sender
            .send_request(Request::get("https://localhost/").body(()).unwrap())
            .await
            .unwrap();
        check.finish().await.unwrap();
        assert_eq!(
            check.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        read(&mut check, b"ok").await;
    });
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn short_keep_alive_does_not_expire_an_active_request() {
    use crate::config::HttpTransportTimeouts;
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let deadlines = HttpTransportTimeouts::new(
        LIMIT,
        Duration::from_secs(1),
        Duration::from_millis(200),
        Duration::from_secs(2),
    )
    .unwrap();
    let config = config(address).with_transport_timeouts(deadlines);
    let router = Router::new().route(
        "/",
        get(|| async {
            tokio::time::sleep(Duration::from_millis(600)).await;
            "ok"
        }),
    );
    let router = apply_standard_router_layers(router, &config);
    let spec = HttpServerSpec::new(config, Router::new()).with_server_tls(tls);
    let requests = client(address, client_config, async |mut sender| {
        let mut check = sender
            .send_request(Request::get("https://localhost/").body(()).unwrap())
            .await
            .unwrap();
        check.finish().await.unwrap();
        assert_eq!(
            check.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        read(&mut check, b"ok").await;
    });
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn idle_client_does_not_hold_shutdown_open_after_response_delivery() {
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let spec = HttpServerSpec::new(config(address), Router::new()).with_server_tls(tls);
    let controller = ShutdownController::new();
    let (tcp, policy) = sockets.prepare(&spec);
    let router = Router::new().route("/", get(|| async { "ok" }));
    let server = serve_http(tcp, router, policy, controller.token());
    let requests = async {
        let endpoint = endpoint(client_config);
        let connection = endpoint
            .connect(address, "localhost")
            .unwrap()
            .await
            .unwrap();
        let (_driver, mut sender) = h3::client::new(h3_quinn::Connection::new(connection.clone()))
            .await
            .unwrap();
        let mut check = sender
            .send_request(Request::get("https://localhost/").body(()).unwrap())
            .await
            .unwrap();
        check.finish().await.unwrap();
        assert_eq!(
            check.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        read(&mut check, b"ok").await;
        assert!(check.recv_data().await.unwrap().is_none());
        controller.begin_shutdown(ShutdownReason::Sigterm);
        timeout(Duration::from_secs(1), connection.closed())
            .await
            .unwrap();
    };
    timeout(LIMIT, async {
        let (result, ()) = tokio::join!(server, requests);
        result.unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn large_frame_allows_progress_but_resets_a_stalled_reader() {
    use crate::config::HttpTransportTimeouts;
    const WINDOW: u32 = 16 * 1024;
    const SIZE: usize = 192 * 1024;
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let deadlines = HttpTransportTimeouts::new(
        LIMIT,
        Duration::from_secs(1),
        LIMIT,
        Duration::from_millis(400),
    )
    .unwrap();
    let config = config(address).with_transport_timeouts(deadlines);
    let router = Router::new().route("/", get(|| async { Bytes::from(vec![42; SIZE]) }));
    let router = apply_standard_router_layers(router, &config);
    let spec = HttpServerSpec::new(config, Router::new()).with_server_tls(tls);
    let mut transport = quinn::TransportConfig::default();
    transport.stream_receive_window(WINDOW.into());
    let endpoint = endpoint_with_transport(client_config, transport);
    let requests = client_on(address, endpoint, async |mut sender| {
        let request = || Request::get("https://localhost/").body(()).unwrap();
        let mut stalled = sender.send_request(request()).await.unwrap();
        stalled.finish().await.unwrap();
        assert_eq!(
            stalled.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        let mut reading = sender.send_request(request()).await.unwrap();
        reading.finish().await.unwrap();
        assert_eq!(
            reading.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        let mut total = 0;
        let mut next_pause = 16 * 1024;
        while let Some(mut chunk) = reading.recv_data().await.unwrap() {
            let bytes = chunk.copy_to_bytes(chunk.remaining());
            assert!(bytes.iter().all(|byte| *byte == 42));
            total += bytes.len();
            if total >= next_pause {
                next_pause += 16 * 1024;
                tokio::time::sleep(Duration::from_millis(75)).await;
            }
        }
        assert_eq!(total, SIZE);
        // The two transfers share a QUIC connection. The reader that stopped
        // granting credit must be reset independently of the active reader.
        loop {
            match stalled.recv_data().await {
                Ok(Some(_)) => continue,
                Err(h3::error::StreamError::RemoteTerminate { code, .. }) => {
                    assert_eq!(code, h3::error::Code::H3_REQUEST_CANCELLED);
                    break;
                }
                _ => panic!("expected a stream-local cancellation"),
            }
        }
    });
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn repeated_malformed_requests_retire_the_connection() {
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let spec = HttpServerSpec::new(config(address), Router::new()).with_server_tls(tls);
    let requests = async {
        let endpoint = endpoint(client_config);
        let connection = endpoint
            .connect(address, "localhost")
            .unwrap()
            .await
            .unwrap();
        let (_driver, mut sender) = h3::client::new(h3_quinn::Connection::new(connection.clone()))
            .await
            .unwrap();
        // One stream window of interrupted exchanges retires the connection.
        for _ in 0..super::super::MAX_REQUEST_STREAMS {
            let req = Request::get("https://localhost/")
                .header(header::TE, "invalid")
                .body(())
                .unwrap();
            let mut stream = sender.send_request(req).await.unwrap();
            stream.finish().await.unwrap();
            assert!(stream.recv_response().await.is_err());
        }
        let closed = timeout(Duration::from_secs(2), connection.closed())
            .await
            .unwrap();
        assert!(matches!(
            closed,
            quinn::ConnectionError::ApplicationClosed(_)
        ));
    };
    run(sockets, spec, Router::new(), requests).await;
}

#[path = "http3_boundary_tests.rs"]
mod boundary;
