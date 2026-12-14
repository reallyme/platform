// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
    routing::{get, post},
};
use bytes::Bytes;
use hyper::client::conn::http2;
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    sync::Notify,
    time::timeout,
};
use tokio_rustls::TlsConnector;

use super::{LIMIT, bind_pair, client, config, endpoint, public_tls, read, run, serve_http};
use crate::{
    config::{
        HttpHeaderBytesLimit, HttpHeaderCountLimit, HttpHeaderLimitConfig, HttpSecurityConfig,
    },
    http::apply_standard_router_layers,
    runtime::HttpServerSpec,
    shutdown::ShutdownReason,
    task::ShutdownController,
};

async fn varint(stream: &mut quinn::RecvStream) -> u64 {
    let first = stream.read_u8().await.unwrap();
    let width = 1_u8 << (first >> 6);
    let mut value = u64::from(first & 0x3f);
    for _ in 1..width {
        value = (value << 8) | u64::from(stream.read_u8().await.unwrap());
    }
    value
}

async fn first_unprocessed_request(connection: &quinn::Connection) -> u64 {
    // Read the peer's control stream independently of the h3 client's
    // interpretation of GOAWAY. Other unidirectional streams carry QPACK.
    let mut control = loop {
        let mut stream = connection.accept_uni().await.unwrap();
        if varint(&mut stream).await == 0 {
            break stream;
        }
    };
    loop {
        let kind = varint(&mut control).await;
        let length = varint(&mut control).await;
        if kind == 7 {
            assert_eq!(length, 1);
            return varint(&mut control).await;
        }
        assert!(length <= 4096);
        let mut buffer = vec![0; usize::try_from(length).unwrap()];
        control.read_exact(&mut buffer).await.unwrap();
    }
}

fn gated_post() -> (Router, Arc<Notify>) {
    let release = Arc::new(Notify::new());
    let gate = release.clone();
    let router = Router::new().route(
        "/",
        post(move || async move {
            Body::from_stream(futures_util::stream::once(async move {
                gate.notified().await;
                Ok::<_, std::convert::Infallible>(Bytes::from_static(b"done"))
            }))
        }),
    );
    (router, release)
}

#[tokio::test]
async fn goaway_excludes_the_last_accepted_post_from_the_retry_range() {
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let spec = HttpServerSpec::new(config(address), Router::new()).with_server_tls(tls);
    let (router, release) = gated_post();
    let controller = ShutdownController::new();
    let (tcp, policy) = sockets.prepare(&spec);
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
        let mut stream = sender
            .send_request(Request::post("https://localhost/").body(()).unwrap())
            .await
            .unwrap();
        stream.finish().await.unwrap();
        assert_eq!(
            stream.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        assert_eq!(stream.id().into_inner(), 0);
        controller.begin_shutdown(ShutdownReason::Sigterm);
        // Client-initiated bidirectional stream IDs advance by four.
        assert_eq!(first_unprocessed_request(&connection).await, 4);
        release.notify_one();
        read(&mut stream, b"done").await;
        assert!(stream.recv_data().await.unwrap().is_none());
    };
    timeout(LIMIT, async {
        let (result, ()) = tokio::join!(server, requests);
        result.unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn tls_dispatch_agrees_with_the_negotiated_protocol() {
    let (sockets, address) = bind_pair().await;
    let (tls, mut client_config) = public_tls();
    let spec = HttpServerSpec::new(config(address), Router::new()).with_server_tls(tls);
    let router = Router::new().route("/", get(|| async { "routed" }));
    let requests = async {
        for protocol in [Some(&b"h2"[..]), Some(b"http/1.1"), None] {
            client_config.alpn_protocols = protocol.into_iter().map(<[u8]>::to_vec).collect();
            let connector = TlsConnector::from(Arc::new(client_config.clone()));
            let tcp = TcpStream::connect(address).await.unwrap();
            let mut socket = connector
                .connect("localhost".try_into().unwrap(), tcp)
                .await
                .unwrap();
            assert_eq!(socket.get_ref().1.alpn_protocol(), protocol);
            socket
                .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .await
                .unwrap();
            let mut response = Vec::new();
            let result = socket.read_to_end(&mut response).await;
            if protocol == Some(b"h2") {
                assert!(response.is_empty());
            } else {
                result.unwrap();
                assert!(response.ends_with(b"routed"));
            }
        }
    };
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn authentication_and_forwarding_fields_cannot_be_supplied_as_trailers() {
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let config = config(address);
    let router = Router::new().route("/", post(|body: Bytes| async move { body }));
    let router = apply_standard_router_layers(router, &config);
    let spec = HttpServerSpec::new(config, Router::new()).with_server_tls(tls);
    let requests = client(address, client_config, async |mut sender| {
        for name in [
            "authorization",
            "cookie",
            "forwarded",
            "x-forwarded-for",
            "content-type",
            "trailer",
        ] {
            let request = Request::post("https://localhost/").body(()).unwrap();
            let mut stream = sender.send_request(request).await.unwrap();
            stream
                .send_data(Bytes::from_static(b"value"))
                .await
                .unwrap();
            let mut trailers = HeaderMap::new();
            trailers.insert(name, "fixture".parse().unwrap());
            stream.send_trailers(trailers).await.unwrap();
            stream.finish().await.unwrap();
            assert!(stream.recv_response().await.is_err(), "{name}");
        }
        let request = Request::post("https://localhost/")
            .header(header::CONTENT_LENGTH, "2")
            .body(())
            .unwrap();
        let mut stream = sender.send_request(request).await.unwrap();
        stream.send_data(Bytes::from_static(b"ok")).await.unwrap();
        stream.finish().await.unwrap();
        assert_eq!(
            stream.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        read(&mut stream, b"ok").await;
    });
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn tls_http2_requires_h2_negotiation() {
    let (sockets, address) = bind_pair().await;
    let (tls, mut client_config) = public_tls();
    let spec = HttpServerSpec::new(config(address), Router::new()).with_server_tls(tls);
    let router = Router::new().route("/", get(|| async { "routed" }));
    let requests = async {
        for protocol in [Some(&b"http/1.1"[..]), None] {
            client_config.alpn_protocols = protocol.into_iter().map(<[u8]>::to_vec).collect();
            let connector = TlsConnector::from(Arc::new(client_config.clone()));
            let tcp = TcpStream::connect(address).await.unwrap();
            let socket = connector
                .connect("localhost".try_into().unwrap(), tcp)
                .await
                .unwrap();
            assert_eq!(socket.get_ref().1.alpn_protocol(), protocol);
            let (mut sender, driver) = http2::handshake(TokioExecutor::new(), TokioIo::new(socket))
                .await
                .unwrap();
            let request = Request::get("https://localhost/")
                .body(Body::empty())
                .unwrap();
            tokio::select! {
                biased;
                response = sender.send_request(request) => assert!(response.is_err()),
                _ = driver => {}
            }
        }
    };
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn initial_wire_budget_stops_incomplete_headers_without_limiting_uploads() {
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let limits = HttpHeaderLimitConfig::new(
        HttpHeaderCountLimit::new(16).unwrap(),
        HttpHeaderBytesLimit::new(1024).unwrap(),
    );
    let config = config(address)
        .with_security_config(HttpSecurityConfig::secure_defaults().with_header_limits(limits));
    let router = Router::new().route("/", post(|body: Bytes| async move { body }));
    let router = apply_standard_router_layers(router, &config);
    let spec = HttpServerSpec::new(config, Router::new()).with_server_tls(tls);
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
        let (mut send, mut recv) = connection.open_bi().await.unwrap();
        // HEADERS with a 2048-byte payload. Leave it incomplete and verify
        // the stream is reset before the five-second header deadline.
        send.write_all(&[0x01, 0x48, 0x00]).await.unwrap();
        send.write_all(&[0; 1024]).await.unwrap();
        let reset = timeout(Duration::from_secs(2), recv.read_chunk(1, true))
            .await
            .unwrap();
        assert!(matches!(reset, Err(quinn::ReadError::Reset(code))
            if code.into_inner() == h3::error::Code::H3_EXCESSIVE_LOAD.value()));

        let request = Request::post("https://localhost/").body(()).unwrap();
        let mut stream = sender.send_request(request).await.unwrap();
        let data = Bytes::from_static(&[7; 4096]);
        stream.send_data(data.clone()).await.unwrap();
        stream.finish().await.unwrap();
        assert_eq!(
            stream.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        read(&mut stream, &data).await;
    };
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn malformed_authorities_and_padded_fields_do_not_reach_the_router() {
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let spec = HttpServerSpec::new(config(address), Router::new()).with_server_tls(tls);
    let router = Router::new().route("/", get(|| async { "routed" }));
    let requests = client(address, client_config, async |mut sender| {
        for (url, field) in [
            ("https://localhost:0/", "value"),
            ("https://user@localhost/", "value"),
            ("https://localhost/", " padded"),
            ("https://localhost/", "padded\t"),
        ] {
            let request = Request::get(url).header("x-test", field).body(()).unwrap();
            let mut stream = sender.send_request(request).await.unwrap();
            stream.finish().await.unwrap();
            assert!(stream.recv_response().await.is_err(), "{url} {field}");
        }
        let mut stream = sender
            .send_request(Request::get("https://localhost/").body(()).unwrap())
            .await
            .unwrap();
        stream.finish().await.unwrap();
        assert_eq!(
            stream.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        read(&mut stream, b"routed").await;
    });
    run(sockets, spec, router, requests).await;
}

#[tokio::test]
async fn peer_goaway_allows_an_accepted_post_to_finish_and_retires_the_connection() {
    let (sockets, address) = bind_pair().await;
    let (tls, client_config) = public_tls();
    let spec = HttpServerSpec::new(config(address), Router::new()).with_server_tls(tls);
    let (router, release) = gated_post();
    let requests = async {
        let endpoint = endpoint(client_config);
        let connection = endpoint
            .connect(address, "localhost")
            .unwrap()
            .await
            .unwrap();
        let (mut driver, mut sender) =
            h3::client::new(h3_quinn::Connection::new(connection.clone()))
                .await
                .unwrap();
        let mut stream = sender
            .send_request(Request::post("https://localhost/").body(()).unwrap())
            .await
            .unwrap();
        stream.finish().await.unwrap();
        assert_eq!(
            stream.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        driver.shutdown(0).await.unwrap();
        release.notify_one();
        read(&mut stream, b"done").await;
        assert!(stream.recv_data().await.unwrap().is_none());
        let closed = timeout(Duration::from_secs(2), connection.closed())
            .await
            .unwrap();
        assert!(
            matches!(closed, quinn::ConnectionError::ApplicationClosed(close)
            if close.error_code.into_inner() == h3::error::Code::H3_NO_ERROR.value()
                && close.reason.is_empty())
        );
    };
    run(sockets, spec, router, requests).await;
}
