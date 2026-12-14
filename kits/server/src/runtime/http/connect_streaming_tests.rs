// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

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
    proto::reallyme::conformance::v1::{CheckRequest, CheckResponse, EchoRequest, EchoResponse},
    rpc::{TRANSPORT_CHECK_RPC_PATH as CHECK, TRANSPORT_ECHO_RPC_PATH as ECHO},
};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::mpsc,
};
use tokio_rustls::TlsConnector;

use super::{serve_http, test_policy};
use crate::{
    config::{
        BindAddress, BodyLimitConfig, ConcurrencyLimitConfigField, CorsConfig, HttpServerConfig,
        RequestBodyLimitBytes, RequestTimeout, RuntimeConcurrencyLimit, TimeoutConfig,
        TrustedProxyHeaders,
    },
    http::apply_standard_router_layers,
    runtime::http2_fixture::identities,
    task::ShutdownController,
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

pub(super) fn check_request() -> Bytes {
    codec::encode_proto(&CheckRequest::default()).unwrap()
}

pub(super) fn assert_serving(response: &[u8]) {
    assert!(
        codec::decode_proto::<CheckResponse>(response)
            .unwrap()
            .serving
    );
}

pub(super) fn echo_message(sequence: u32) -> Bytes {
    let request = EchoRequest {
        sequence,
        ..Default::default()
    };
    Envelope::data(codec::encode_proto(&request).unwrap()).encode()
}

pub(super) fn assert_finished(end: &[u8]) {
    // Connect uses a JSON object even on protobuf streams. With no error
    // or trailing metadata its complete representation is an empty object.
    let empty = serde_json::to_vec(&buffa_types::Empty::default()).unwrap();
    assert_eq!(end, Envelope::end_stream(empty.into()).encode());
}

pub(super) fn router(address: SocketAddr) -> Router {
    let rpc = Arc::new(Fixture).register(connectrpc::Router::new());
    let config = HttpServerConfig::with_concurrency_limit(
        BindAddress::new(address).unwrap(),
        CorsConfig::no_cors(),
        TimeoutConfig::new(RequestTimeout::new(Duration::from_secs(5)).unwrap()),
        BodyLimitConfig::new(RequestBodyLimitBytes::new(4096).unwrap()),
        RuntimeConcurrencyLimit::new(1, ConcurrencyLimitConfigField::HttpInFlightRequests).unwrap(),
    );
    apply_standard_router_layers(
        Router::new().fallback_service(rpc.into_axum_service()),
        &config,
    )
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
        _ = connection => panic!("connection ended before terminal envelopes"),
        () = requests => {}
    }
}

#[tokio::test]
async fn native_mtls_multiplexes_connect_duplex_and_unary() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (tls, connector, _) = identities();
    let mut policy = test_policy(TrustedProxyHeaders::ignore_all());
    policy.tls = Some(tls.into());
    let controller = ShutdownController::new();
    let server = serve_http(listener, router(address), policy, controller.token());
    tokio::select! {
        _ = server => panic!("listener exited before client"),
        result = tokio::time::timeout(Duration::from_secs(7), client(connector, address)) => result.unwrap(),
    }
}
