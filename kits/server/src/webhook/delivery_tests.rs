// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{MAX_IN_FLIGHT, WebhookEncoding, WebhookEndpoint, WebhookErrorReason};
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{Response, server::conn::http1, service::service_fn};
use hyper_util::rt::TokioIo;
use rustls::{RootCertStore, ServerConfig, pki_types::PrivateKeyDer, server::WebPkiClientVerifier};
use std::{net::Ipv4Addr, sync::Arc, time::Duration};
use tokio::{io::AsyncReadExt, net::TcpListener, time::timeout};
use tokio_rustls::TlsAcceptor;
use zeroize::Zeroizing;

const METHOD: &str = "/test.v1.Callback/OnEvent";

#[derive(Clone, Copy, PartialEq)]
enum ClientAuth {
    Required,
    Omitted,
    WrongTrust,
}

struct Fixture {
    listener: TcpListener,
    endpoint: WebhookEndpoint,
    acceptor: TlsAcceptor,
}

async fn fixture(auth: ClientAuth) -> Fixture {
    #[allow(
        deprecated,
        reason = "Use the same explicit ring provider as the webhook-only build."
    )]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let receiver = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    let client = rcgen::generate_simple_self_signed(vec!["sender.test".to_owned()]).unwrap();
    let mut server_roots = RootCertStore::empty();
    server_roots.add(receiver.cert.der().clone()).unwrap();
    let mut sender_roots = RootCertStore::empty();
    sender_roots.add(client.cert.der().clone()).unwrap();
    let tls = ServerConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .unwrap();
    let tls = if auth == ClientAuth::Omitted {
        tls.with_no_client_auth()
    } else {
        let trust = if auth == ClientAuth::WrongTrust {
            server_roots.clone()
        } else {
            sender_roots
        };
        let verifier =
            WebPkiClientVerifier::builder_with_provider(Arc::new(trust), provider.clone())
                .build()
                .unwrap();
        tls.with_client_cert_verifier(verifier)
    };
    let mut tls = tls
        .with_single_cert(
            vec![receiver.cert.der().clone()],
            PrivateKeyDer::try_from(receiver.signing_key.serialize_der()).unwrap(),
        )
        .unwrap();
    tls.alpn_protocols = vec![b"http/1.1".to_vec()];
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
    Fixture {
        listener,
        endpoint,
        acceptor: TlsAcceptor::from(Arc::new(tls)),
    }
}

#[tokio::test]
async fn fresh_client_proof_and_exact_unary_wire_on_each_attempt() {
    let fixture = fixture(ClientAuth::Required).await;
    for encoding in [WebhookEncoding::Json, WebhookEncoding::Protobuf] {
        let receive = async {
            let (tcp, _) = fixture.listener.accept().await.unwrap();
            let socket = fixture.acceptor.accept(tcp).await.unwrap();
            assert_eq!(socket.get_ref().1.peer_certificates().unwrap().len(), 1);
            let service = service_fn(
                |request: hyper::Request<hyper::body::Incoming>| async move {
                    assert_eq!(request.method(), "POST");
                    assert_eq!(request.uri().path(), METHOD);
                    assert_eq!(request.headers()["connect-protocol-version"], "1");
                    assert_eq!(request.headers()["content-type"], encoding.content_type());
                    assert_eq!(request.headers()["accept-encoding"], "identity");
                    assert_eq!(
                        request.into_body().collect().await.unwrap().to_bytes(),
                        "event"
                    );
                    Ok::<_, std::convert::Infallible>(
                        Response::builder()
                            .header("content-type", encoding.content_type())
                            .body(Full::new(Bytes::from_static(b"ack")))
                            .unwrap(),
                    )
                },
            );
            http1::Builder::new()
                .serve_connection(TokioIo::new(socket), service)
                .await
                .unwrap();
        };
        let send = fixture
            .endpoint
            .deliver(METHOD, encoding, Zeroizing::new(b"event".to_vec()));
        let (result, ()) = timeout(Duration::from_secs(7), async {
            tokio::join!(send, receive)
        })
        .await
        .unwrap();
        assert_eq!(result.unwrap(), "ack");
    }
}

#[tokio::test]
async fn absent_certificate_request_never_receives_http_data() {
    let fixture = fixture(ClientAuth::Omitted).await;
    let receive = async {
        let (tcp, _) = fixture.listener.accept().await.unwrap();
        let mut socket = fixture.acceptor.accept(tcp).await.unwrap();
        let mut byte = [0; 1];
        assert!(!matches!(socket.read(&mut byte).await, Ok(1)));
    };
    let send = fixture
        .endpoint
        .deliver(METHOD, WebhookEncoding::Json, Zeroizing::new(vec![1]));
    let (result, ()) = timeout(Duration::from_secs(7), async {
        tokio::join!(send, receive)
    })
    .await
    .unwrap();
    assert_eq!(result, Err(WebhookErrorReason::Transport));
}

#[tokio::test]
async fn receiver_rejecting_the_dispatch_identity_cannot_acknowledge() {
    let fixture = fixture(ClientAuth::WrongTrust).await;
    let receive = async {
        let (tcp, _) = fixture.listener.accept().await.unwrap();
        assert!(fixture.acceptor.accept(tcp).await.is_err());
    };
    let send = fixture
        .endpoint
        .deliver(METHOD, WebhookEncoding::Json, Zeroizing::new(vec![1]));
    let (result, ()) = timeout(Duration::from_secs(7), async {
        tokio::join!(send, receive)
    })
    .await
    .unwrap();
    assert_eq!(result, Err(WebhookErrorReason::Transport));
}

#[tokio::test(start_paused = true)]
async fn clones_share_capacity_and_cancellation_and_timeout_return_slots() {
    let fixture = fixture(ClientAuth::Required).await;
    let capacity = &fixture.endpoint.capacity;
    let clone = fixture.endpoint.clone();
    let all = capacity
        .try_acquire_many(u32::try_from(MAX_IN_FLIGHT).unwrap())
        .unwrap();
    let attempt = || clone.deliver(METHOD, WebhookEncoding::Json, Zeroizing::new(vec![1]));
    assert_eq!(attempt().await, Err(WebhookErrorReason::Busy));
    drop(all);
    let mut cancelled = Box::pin(attempt());
    assert!(futures_util::poll!(&mut cancelled).is_pending());
    assert_eq!(capacity.available_permits(), MAX_IN_FLIGHT - 1);
    drop(cancelled);
    assert_eq!(capacity.available_permits(), MAX_IN_FLIGHT);
    let mut expired = Box::pin(attempt());
    assert!(futures_util::poll!(&mut expired).is_pending());
    tokio::time::advance(super::ATTEMPT_TIMEOUT).await;
    assert_eq!(expired.await, Err(WebhookErrorReason::Timeout));
    assert_eq!(capacity.available_permits(), MAX_IN_FLIGHT);
}

#[test]
fn provisioning_rejects_invalid_destination_and_nonmatching_identity() {
    #[allow(deprecated, reason = "Use the explicitly enabled provider.")]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let first = rcgen::generate_simple_self_signed(vec!["first.test".to_owned()]).unwrap();
    let other = rcgen::generate_simple_self_signed(vec!["other.test".to_owned()]).unwrap();
    let mut roots = RootCertStore::empty();
    roots.add(first.cert.der().clone()).unwrap();
    let build = |address: &str, name: &'static str, key: &rcgen::KeyPair| {
        WebhookEndpoint::new(
            address.parse().unwrap(),
            name.try_into().unwrap(),
            provider.clone(),
            roots.clone(),
            vec![first.cert.der().clone()],
            PrivateKeyDer::try_from(key.serialize_der()).unwrap(),
        )
    };
    for invalid in [
        build("127.0.0.1:0", "localhost", &first.signing_key),
        build("0.0.0.0:443", "localhost", &first.signing_key),
        build("224.0.0.1:443", "localhost", &first.signing_key),
        build("127.0.0.1:443", "127.0.0.2", &first.signing_key),
        build("127.0.0.1:443", "localhost", &other.signing_key),
    ] {
        assert!(matches!(invalid, Err(WebhookErrorReason::Configuration)));
    }
}

#[tokio::test]
async fn json_post_uses_pinned_destination_without_rpc_headers_or_retries() {
    use super::{JsonWebhookEndpoint, MAX_EVENT};
    use hyper::StatusCode;

    let fixture = fixture(ClientAuth::Required).await;
    let endpoint = JsonWebhookEndpoint::new(fixture.endpoint.clone(), "/hooks/stock").unwrap();
    for invalid in [
        Vec::new(),
        b"{".to_vec(),
        b"{}{}".to_vec(),
        vec![0xff],
        vec![0; MAX_EVENT + 1],
    ] {
        assert_eq!(
            endpoint.deliver(Zeroizing::new(invalid)).await,
            Err(WebhookErrorReason::Request)
        );
    }
    const EVENT: &[u8] = br#"{"stock":2}"#;
    let reserved = fixture
        .endpoint
        .capacity
        .try_acquire_many(u32::try_from(MAX_IN_FLIGHT).unwrap())
        .unwrap();
    assert_eq!(
        endpoint.deliver(Zeroizing::new(EVENT.to_vec())).await,
        Err(WebhookErrorReason::Busy)
    );
    drop(reserved);

    let receive = async {
        let (tcp, _) = fixture.listener.accept().await.unwrap();
        let socket = fixture.acceptor.accept(tcp).await.unwrap();
        let service = service_fn(
            |request: hyper::Request<hyper::body::Incoming>| async move {
                assert_eq!(request.method(), "POST");
                assert_eq!(request.uri(), "/hooks/stock");
                assert_eq!(request.headers()["content-type"], "application/json");
                assert!(!request.headers().contains_key("connect-protocol-version"));
                assert_eq!(
                    &request.into_body().collect().await.unwrap().to_bytes()[..],
                    EVENT
                );
                Ok::<_, std::convert::Infallible>(
                    Response::builder()
                        .status(204)
                        .body(Full::new(Bytes::new()))
                        .unwrap(),
                )
            },
        );
        http1::Builder::new()
            .serve_connection(TokioIo::new(socket), service)
            .await
            .unwrap();
    };
    let send = endpoint.deliver(Zeroizing::new(EVENT.to_vec()));
    let (result, ()) = timeout(Duration::from_secs(7), async {
        tokio::join!(send, receive)
    })
    .await
    .unwrap();
    assert_eq!(result, Ok(StatusCode::NO_CONTENT));
}

async fn dispatcher(fixture: &Fixture) -> crate::runtime::VerifiedClientCertificate {
    let client = async {
        let tcp = tokio::net::TcpStream::connect(fixture.endpoint.address)
            .await
            .unwrap();
        fixture.endpoint.tls.connect(tcp).await.unwrap()
    };
    let server = async {
        let (tcp, _) = fixture.listener.accept().await.unwrap();
        let socket = fixture.acceptor.accept(tcp).await.unwrap();
        crate::runtime::VerifiedClientCertificate::from_connection(socket.get_ref().1).unwrap()
    };
    let (_, identity) = timeout(Duration::from_secs(3), async {
        tokio::join!(client, server)
    })
    .await
    .unwrap();
    identity
}

fn relay_request(
    peer: crate::runtime::VerifiedClientCertificate,
    body: axum::body::Body,
) -> axum::extract::Request {
    use crate::http::{HttpListenerIdentity, HttpListenerName, HttpListenerVisibility};
    hyper::Request::post(METHOD)
        .header("content-type", "application/json")
        .extension(peer)
        .extension(HttpListenerIdentity::new(
            HttpListenerName::new("dispatch").unwrap(),
            HttpListenerVisibility::Private,
            None,
        ))
        .body(body)
        .unwrap()
}

#[tokio::test]
async fn relay_reserves_before_reading_and_returns_capacity_on_cancel() {
    use axum::body::Body;
    use hyper::StatusCode;
    use tower::ServiceExt;
    let fixture = fixture(ClientAuth::Required).await;
    let peer = dispatcher(&fixture).await;
    let endpoint = Arc::new(fixture.endpoint.clone());
    let route = super::relay_route(METHOD, Arc::new(move |_, _| Some(endpoint.clone())));
    let capacity = &fixture.endpoint.capacity;
    let stalled =
        || Body::from_stream(futures_util::stream::pending::<Result<Bytes, std::io::Error>>());
    let mut first = Box::pin(
        route
            .clone()
            .oneshot(relay_request(peer.clone(), stalled())),
    );
    assert!(futures_util::poll!(&mut first).is_pending());
    assert_eq!(capacity.available_permits(), MAX_IN_FLIGHT - 1);
    let rest = capacity
        .try_acquire_many(u32::try_from(MAX_IN_FLIGHT - 1).unwrap())
        .unwrap();
    let overloaded = route.oneshot(relay_request(peer, stalled()));
    let reply = timeout(Duration::from_secs(1), overloaded)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(reply.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(reply.headers()["cache-control"], "no-store");
    drop(rest);
    drop(first);
    assert_eq!(capacity.available_permits(), MAX_IN_FLIGHT);
}

#[tokio::test]
async fn relay_withholds_acknowledgement_after_registration_removal() {
    use axum::body::Body;
    use hyper::StatusCode;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tower::ServiceExt;

    let fixture = fixture(ClientAuth::Required).await;
    let peer = dispatcher(&fixture).await;
    let endpoint = Arc::new(fixture.endpoint.clone());
    let granted = Arc::new(AtomicBool::new(true));
    let permission = granted.clone();
    let route = super::relay_route(
        METHOD,
        Arc::new(move |_, _| permission.load(Ordering::Acquire).then(|| endpoint.clone())),
    );
    let receive = async {
        let (tcp, _) = fixture.listener.accept().await.unwrap();
        let socket = fixture.acceptor.accept(tcp).await.unwrap();
        let service = service_fn(move |request: hyper::Request<hyper::body::Incoming>| {
            let granted = granted.clone();
            async move {
                assert_eq!(
                    request.into_body().collect().await.unwrap().to_bytes(),
                    "{}"
                );
                granted.store(false, Ordering::Release);
                Ok::<_, std::convert::Infallible>(
                    Response::builder()
                        .header("content-type", "application/json")
                        .body(Full::new(Bytes::from_static(br#"{"ack":true}"#)))
                        .unwrap(),
                )
            }
        });
        http1::Builder::new()
            .serve_connection(TokioIo::new(socket), service)
            .await
            .unwrap();
    };
    let send = route.oneshot(relay_request(peer, Body::from("{}")));
    let (response, ()) = timeout(Duration::from_secs(7), async {
        tokio::join!(send, receive)
    })
    .await
    .unwrap();
    let response = response.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(response.headers()["cache-control"], "no-store");
    assert_eq!(fixture.endpoint.capacity.available_permits(), MAX_IN_FLIGHT);
}
