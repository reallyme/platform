// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{net::SocketAddr, sync::Arc};

use axum::{
    body::{Body, Bytes},
    http::{Request, StatusCode, header},
};
use hyper::body::Buf;
use hyper::client::conn::http2;
use hyper_util::rt::{TokioExecutor, TokioIo};
use quinn::{Endpoint, crypto::rustls::QuicClientConfig};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

use super::{CHECK, ECHO, PROTO, assert_finished, assert_serving, check_request, echo_message};

async fn read(
    stream: &mut h3::client::RequestStream<h3_quinn::BidiStream<Bytes>, Bytes>,
    expected: &[u8],
) {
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
    let request = rpc(CHECK, "application/proto").map(|()| Body::from(check_request()));
    tokio::select! {
        _ = driver => unreachable!("HTTP/2 driver stopped"),
        () = async {
            let response = sender.send_request(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers()[header::ALT_SVC], format!("h3=\":{}\"; ma=300", address.port()));
            // The HTTP/3 subscription still owns the only stream permit.
            let extra = rpc(ECHO, PROTO)
                .map(|()| Body::from(echo_message(1)));
            let busy = sender.send_request(extra).await.unwrap();
            assert_eq!(busy.status(), StatusCode::SERVICE_UNAVAILABLE);
        } => {}
    }
}

pub(super) async fn exchange(address: SocketAddr, connector: TlsConnector) {
    let mut config = connector.config().as_ref().clone();
    config.alpn_protocols = vec![b"h3".to_vec()];
    let mut endpoint = Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
    let crypto = QuicClientConfig::try_from(config).unwrap();
    endpoint.set_default_client_config(quinn::ClientConfig::new(Arc::new(crypto)));
    let quic = endpoint
        .connect(address, "localhost")
        .unwrap()
        .await
        .unwrap();
    let (mut driver, mut sender) = h3::client::new(h3_quinn::Connection::new(quic))
        .await
        .unwrap();
    let requests = async {
        for (path, data) in super::modes::requests() {
            let mut stream = sender.send_request(rpc(path, PROTO)).await.unwrap();
            stream.send_data(data).await.unwrap();
            stream.finish().await.unwrap();
            assert_eq!(
                stream.recv_response().await.unwrap().status(),
                StatusCode::OK
            );
            let mut reply = Vec::new();
            while let Some(mut chunk) = stream.recv_data().await.unwrap() {
                reply.extend_from_slice(&chunk.copy_to_bytes(chunk.remaining()));
            }
            super::modes::assert_response(path, &reply);
        }
        let echo = || rpc(ECHO, PROTO);
        let mut stream = sender.send_request(echo()).await.unwrap();
        let message = echo_message(1);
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
        check.send_data(check_request()).await.unwrap();
        check.finish().await.unwrap();
        assert_eq!(
            check.recv_response().await.unwrap().status(),
            StatusCode::OK
        );
        let mut reply = Vec::new();
        while let Some(mut chunk) = check.recv_data().await.unwrap() {
            reply.extend_from_slice(&chunk.copy_to_bytes(chunk.remaining()));
        }
        assert_serving(&reply);
        fallback(address, connector).await;
        let message = echo_message(2);
        stream.send_data(message.clone()).await.unwrap();
        read(&mut stream, &message).await;
        stream.finish().await.unwrap();
        let mut end = Vec::new();
        while let Some(mut chunk) = stream.recv_data().await.unwrap() {
            end.extend_from_slice(&chunk.copy_to_bytes(chunk.remaining()));
        }
        assert_finished(&end);
    };
    tokio::select! {
        biased;
        () = requests => {},
        error = driver.wait_idle() => unreachable!("unexpected HTTP/3 close {error:?}"),
    }
}
