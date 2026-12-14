// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![allow(clippy::unwrap_used)]

#[cfg(feature = "http3")]
#[path = "connect/http3.rs"]
mod http3;
#[path = "connect/modes.rs"]
mod modes;

use std::{convert::Infallible, net::SocketAddr, sync::Arc, time::Duration};

use axum::{
    Router,
    body::{Body, Bytes},
};
use connectrpc::{
    InboundStream, RequestContext, Response, ServiceRequest, ServiceResult, ServiceStream, codec,
    envelope::Envelope,
};
use futures_util::{TryStreamExt, stream};
use http_body_util::{BodyExt, Limited};
use hyper::{Request, StatusCode, body::Incoming, client::conn::http2};
use hyper_util::rt::{TokioExecutor, TokioIo};
use platform_transport_conformance::generated::{
    connect::reallyme::conformance::v1::{TransportService, TransportServiceExt},
    proto::reallyme::conformance::v1::{
        CheckRequest, CheckResponse, CollectRequest, CollectResponse, EchoRequest, EchoResponse,
        WatchRequest, WatchResponse,
    },
    rpc::{TRANSPORT_CHECK_RPC_PATH as CHECK, TRANSPORT_ECHO_RPC_PATH as ECHO},
};
use tokio::{net::TcpStream, sync::mpsc};
use tokio_rustls::TlsConnector;

use reallyme_server_kit::{
    config::{
        BindAddress, BodyLimitConfig, ConcurrencyLimitConfigField, CorsConfig, HttpServerConfig,
        LogFormat, MetricsIdleTimeout, ObservabilityConfig, RequestBodyLimitBytes, RequestTimeout,
        RuntimeConcurrencyLimit, ServiceEnvironment, TimeoutConfig,
    },
    health::Readiness,
    runtime::{HttpServerSpec, ListenerMutualTls, ServerRuntime, VerifiedClientCertificate},
    startup::ServerName,
    task::ShutdownTimeout,
    version::BuildInfo,
};
use rustls::{
    ClientConfig, RootCertStore,
    pki_types::{CertificateDer, PrivateKeyDer},
};

const PROTO: &str = "application/connect+proto";
const JSON: &str = "application/connect+json";

struct Fixture;

// The generated trait permits any Encodable representation. Return the
// generated response messages so both codecs exercise the same schema.
#[allow(refining_impl_trait)]
impl TransportService for Fixture {
    async fn check(
        &self,
        _: RequestContext,
        _: ServiceRequest<'_, CheckRequest>,
    ) -> ServiceResult<CheckResponse> {
        Response::ok(CheckResponse {
            serving: true,
            ..Default::default()
        })
    }

    async fn watch(
        &self,
        _: RequestContext,
        _: ServiceRequest<'_, WatchRequest>,
    ) -> ServiceResult<ServiceStream<WatchResponse>> {
        Response::stream_ok(stream::iter([1, 2].map(|sequence| {
            Ok(WatchResponse {
                sequence,
                ..Default::default()
            })
        })))
    }

    async fn collect(
        &self,
        _: RequestContext,
        mut requests: InboundStream<CollectRequest>,
    ) -> ServiceResult<CollectResponse> {
        let mut count = 0_u32;
        while requests.try_next().await?.is_some() {
            count = count.checked_add(1).unwrap();
        }
        Response::ok(CollectResponse {
            count,
            ..Default::default()
        })
    }

    async fn echo(
        &self,
        _: RequestContext,
        requests: InboundStream<EchoRequest>,
    ) -> ServiceResult<ServiceStream<EchoResponse>> {
        Response::stream_ok(requests.map_ok(|message| EchoResponse {
            sequence: message.view().sequence,
            ..Default::default()
        }))
    }
}

fn check_request() -> Bytes {
    codec::encode_proto(&CheckRequest::default()).unwrap()
}

fn assert_serving(response: &[u8]) {
    assert!(
        codec::decode_proto::<CheckResponse>(response)
            .unwrap()
            .serving
    );
}

fn echo_message(sequence: u32) -> Bytes {
    let request = EchoRequest {
        sequence,
        ..Default::default()
    };
    Envelope::data(codec::encode_proto(&request).unwrap()).encode()
}

fn assert_finished(end: &[u8]) {
    // Connect uses a JSON object even on protobuf streams. With no error
    // or trailing metadata its complete representation is an empty object.
    let empty = serde_json::to_vec(&buffa_types::Empty::default()).unwrap();
    assert_eq!(end, Envelope::end_stream(empty.into()).encode());
}

fn identities() -> (ListenerMutualTls, TlsConnector, CertificateDer<'static>) {
    #[allow(deprecated, reason = "Use the explicitly enabled provider.")]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let server = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    let client = rcgen::generate_simple_self_signed(vec!["sender.test".to_owned()]).unwrap();
    let mut roots = RootCertStore::empty();
    roots.add(server.cert.der().clone()).unwrap();
    let mut clients = RootCertStore::empty();
    clients.add(client.cert.der().clone()).unwrap();
    let tls = ListenerMutualTls::new(
        provider.clone(),
        clients,
        vec![server.cert.der().clone()],
        PrivateKeyDer::try_from(server.signing_key.serialize_der()).unwrap(),
    )
    .unwrap();
    let mut config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_client_auth_cert(
            vec![client.cert.der().clone()],
            PrivateKeyDer::try_from(client.signing_key.serialize_der()).unwrap(),
        )
        .unwrap();
    config.alpn_protocols = vec![b"h2".to_vec()];
    (
        tls,
        TlsConnector::from(Arc::new(config)),
        client.cert.der().clone(),
    )
}

fn listener_config(address: SocketAddr) -> HttpServerConfig {
    HttpServerConfig::with_concurrency_limit(
        BindAddress::new(address).unwrap(),
        CorsConfig::no_cors(),
        TimeoutConfig::new(RequestTimeout::new(Duration::from_secs(5)).unwrap()),
        BodyLimitConfig::new(RequestBodyLimitBytes::new(4096).unwrap()),
        RuntimeConcurrencyLimit::new(1, ConcurrencyLimitConfigField::HttpInFlightRequests).unwrap(),
    )
}

fn runtime(
    address: SocketAddr,
    readiness: Readiness,
    tls: ListenerMutualTls,
    leaf: CertificateDer<'static>,
) -> ServerRuntime {
    let rpc = Arc::new(Fixture).register(connectrpc::Router::new());
    let router = Router::new()
        .fallback_service(rpc.into_axum_service())
        .layer(axum::middleware::from_fn(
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
    let config = listener_config(address);
    #[cfg(feature = "http3")]
    let config =
        config.with_http3_config(reallyme_server_kit::config::Http3ServerConfig::enable().unwrap());
    let name = ServerName::new("connect-test").unwrap();
    let observability = ObservabilityConfig::new(
        ServiceEnvironment::Local,
        LogFormat::PlainText,
        false,
        "warn".to_owned(),
        MetricsIdleTimeout::new(Duration::from_secs(60)).unwrap(),
    )
    .unwrap();
    ServerRuntime::builder()
        .server_name(name.clone())
        .observability_config(observability)
        .build_info(BuildInfo::new(name, env!("CARGO_PKG_VERSION")))
        .readiness(readiness)
        .shutdown_timeout(ShutdownTimeout::new(Duration::from_secs(2)).unwrap())
        .http_server(HttpServerSpec::new(config, router).with_mutual_tls(tls))
        .build()
        .unwrap()
}

fn request(address: SocketAddr, path: &str, content_type: &str, body: Body) -> Request<Body> {
    Request::post(format!("https://localhost:{}{path}", address.port()))
        .version(hyper::Version::HTTP_2)
        .header("content-type", content_type)
        .header("connect-protocol-version", "1")
        .body(body)
        .unwrap()
}

async fn read_echo(body: &mut Incoming, message: &[u8]) {
    // HTTP/2 may split a single Connect envelope across transport frames.
    let mut data = Vec::new();
    while data.len() < message.len() {
        let frame = body.frame().await.unwrap().unwrap().into_data().unwrap();
        data.extend_from_slice(&frame);
    }
    assert_eq!(data, message);
}

async fn exchange(
    sender: &mut http2::SendRequest<Body>,
    address: SocketAddr,
    media: &'static str,
    message: Bytes,
) {
    let (input, receiver) = mpsc::channel::<Bytes>(1);
    let frames = stream::unfold(receiver, |mut receiver| async move {
        let data = receiver.recv().await?;
        Some((Ok::<_, Infallible>(data), receiver))
    });
    input.send(message.clone()).await.unwrap();
    let response = sender
        .send_request(request(address, ECHO, media, Body::from_stream(frames)))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], media);
    let mut body = response.into_body();
    read_echo(&mut body, &message).await;

    // The same connection has one occupied subscription slot. A second
    // subscription must fail promptly while an ordinary RPC still succeeds.
    let extra = request(address, ECHO, media, Body::from(message.clone()));
    let busy = sender.send_request(extra).await.unwrap();
    assert_eq!(busy.status(), StatusCode::SERVICE_UNAVAILABLE);
    Limited::new(busy.into_body(), 4096)
        .collect()
        .await
        .unwrap();
    let unary = request(
        address,
        CHECK,
        "application/proto",
        Body::from(check_request()),
    );
    let response = sender.send_request(unary).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "application/proto");
    let reply = Limited::new(response.into_body(), 4096)
        .collect()
        .await
        .unwrap();
    assert_serving(&reply.to_bytes());

    input.send(message.clone()).await.unwrap();
    read_echo(&mut body, &message).await;
    drop(input);
    let end = Limited::new(body, 4096).collect().await.unwrap().to_bytes();
    assert_finished(&end);
}

async fn client(connector: TlsConnector, address: SocketAddr) {
    let tcp = TcpStream::connect(address).await.unwrap();
    let socket = connector
        .connect("localhost".try_into().unwrap(), tcp)
        .await
        .unwrap();
    assert_eq!(socket.get_ref().1.alpn_protocol(), Some(&b"h2"[..]));
    let (mut sender, connection) = http2::handshake(TokioExecutor::new(), TokioIo::new(socket))
        .await
        .unwrap();
    let requests = async {
        for (path, data) in modes::requests() {
            let request = request(address, path, PROTO, Body::from(data));
            let response = sender.send_request(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let reply = Limited::new(response.into_body(), 4096)
                .collect()
                .await
                .unwrap()
                .to_bytes();
            modes::assert_response(path, &reply);
        }
        exchange(&mut sender, address, PROTO, echo_message(41)).await;
        // JSON is an explicit codec choice. Test it separately from the
        // workspace's binary-only service contracts.
        let json = serde_json::to_vec(&EchoRequest {
            sequence: 42,
            ..Default::default()
        })
        .unwrap();
        let message = Envelope::data(json.into()).encode();
        if connectrpc::Protocol::detect_from_content_type(JSON).is_some() {
            exchange(&mut sender, address, JSON, message).await;
        } else {
            let unsupported = request(address, ECHO, JSON, Body::from(message));
            let response = sender.send_request(unsupported).await.unwrap();
            assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
            Limited::new(response.into_body(), 4096)
                .collect()
                .await
                .unwrap();
            exchange(&mut sender, address, PROTO, echo_message(41)).await;
        }
    };
    tokio::select! {
        _ = connection => unreachable!("connection ended before terminal envelopes"),
        () = requests => {}
    }
}

// The runtime binds the port itself. Avoid choosing a TCP port already
// in use for UDP when exercising the shared HTTP/2 and HTTP/3 listener.
fn reserve_port() -> std::io::Result<(std::net::TcpListener, Option<std::net::UdpSocket>)> {
    const MAX_BIND_ATTEMPTS: usize = 16;
    for _ in 0..MAX_BIND_ATTEMPTS {
        let tcp = std::net::TcpListener::bind("127.0.0.1:0")?;
        if !cfg!(feature = "http3") {
            return Ok((tcp, None));
        }
        match std::net::UdpSocket::bind(tcp.local_addr()?) {
            Ok(udp) => return Ok((tcp, Some(udp))),
            Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => continue,
            Err(error) => return Err(error),
        }
    }
    Err(std::io::ErrorKind::AddrInUse.into())
}

#[tokio::test]
async fn native_mtls_multiplexes_connect_duplex_and_unary() {
    let sockets = reserve_port().unwrap();
    let address = sockets.0.local_addr().unwrap();
    let (tls, connector, leaf) = identities();
    let readiness = Readiness::new();
    let server = runtime(address, readiness.clone(), tls, leaf);
    let requests = async {
        let mut watcher = readiness.watch();
        while !readiness.is_ready() {
            watcher.changed().await.unwrap();
        }
        client(connector.clone(), address).await;
        #[cfg(feature = "http3")]
        http3::exchange(address, connector).await;
    };
    drop(sockets);
    tokio::select! {
        result = server.run() => unreachable!("listener exited before client {result:?}"),
        result = tokio::time::timeout(Duration::from_secs(10), requests) => result.unwrap(),
    }
}
