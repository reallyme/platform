// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{Http2ClientErrorReason, MAX_PENDING_REQUESTS, MutualTlsHttp2Client, server_name};
use crate::http::RequestTimeout;
use axum::{body::Body, http::Request};
use rustls::{RootCertStore, ServerConfig, pki_types::PrivateKeyDer, server::WebPkiClientVerifier};
use std::{sync::Arc, time::Duration};
use tokio::{io::AsyncReadExt, net::TcpListener};
use tokio_rustls::TlsAcceptor;

#[test]
fn authority_requires_one_server_name_and_a_usable_port() {
    for valid in [
        "localhost",
        "upstream.test:9443",
        "127.0.0.1:443",
        "[::1]:443",
    ] {
        assert!(server_name(&valid.parse().unwrap()).is_ok());
    }
    for invalid in [
        "user@upstream.test",
        "upstream.test:0",
        "upstream.test:",
        "upstream.test:70000",
        "upstream.test:abc",
    ] {
        if let Ok(authority) = invalid.parse() {
            assert!(matches!(
                server_name(&authority),
                Err(Http2ClientErrorReason::Authority)
            ));
        }
    }
}

async fn fixture(auth: bool, h2: bool) -> (TcpListener, TlsAcceptor, MutualTlsHttp2Client) {
    #[allow(
        deprecated,
        reason = "Use the explicit provider enabled for this feature."
    )]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let server = rcgen::generate_simple_self_signed(vec!["127.0.0.1".to_owned()]).unwrap();
    let client = rcgen::generate_simple_self_signed(vec!["client.test".to_owned()]).unwrap();
    let mut trust = RootCertStore::empty();
    trust.add(server.cert.der().clone()).unwrap();
    let mut clients = RootCertStore::empty();
    clients.add(client.cert.der().clone()).unwrap();
    let builder = ServerConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .unwrap();
    let builder = if auth {
        let verifier =
            WebPkiClientVerifier::builder_with_provider(Arc::new(clients), provider.clone())
                .build()
                .unwrap();
        builder.with_client_cert_verifier(verifier)
    } else {
        builder.with_no_client_auth()
    };
    let mut config = builder
        .with_single_cert(
            vec![server.cert.der().clone()],
            PrivateKeyDer::try_from(server.signing_key.serialize_der()).unwrap(),
        )
        .unwrap();
    if h2 {
        config.alpn_protocols = vec![b"h2".to_vec()];
    }
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client = MutualTlsHttp2Client::new(
        listener.local_addr().unwrap().to_string().parse().unwrap(),
        provider,
        trust,
        vec![client.cert.der().clone()],
        PrivateKeyDer::try_from(client.signing_key.serialize_der()).unwrap(),
    )
    .unwrap();
    (listener, TlsAcceptor::from(Arc::new(config)), client)
}

#[tokio::test]
async fn refuses_to_start_http_without_client_proof_and_negotiated_h2() {
    for (auth, h2) in [(true, false), (false, true)] {
        let (listener, acceptor, client) = fixture(auth, h2).await;
        let receive = async {
            let (socket, _) = listener.accept().await.unwrap();
            let mut tls = acceptor.accept(socket).await.unwrap();
            assert_eq!(tls.get_ref().1.peer_certificates().is_some(), auth);
            let mut byte = [0; 1];
            assert!(!matches!(tls.read(&mut byte).await, Ok(1)));
        };
        let request = Request::post("/test.v1.Service/Call")
            .body(Body::from("event"))
            .unwrap();
        let budget = RequestTimeout::new(Duration::from_secs(3)).unwrap();
        let result = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(client.request(request, budget), receive)
        })
        .await
        .unwrap();
        assert!(matches!(result.0, Err(Http2ClientErrorReason::Transport)));
    }
}

#[tokio::test]
async fn rejects_destination_overrides_before_opening_a_connection() {
    let (_listener, _acceptor, client) = fixture(true, true).await;
    let budget = RequestTimeout::new(Duration::from_secs(1)).unwrap();
    for builder in [
        Request::post("https://elsewhere.test/rpc"),
        Request::post("//elsewhere.test/rpc"),
        Request::post("/rpc").header("host", "elsewhere.test"),
    ] {
        let result = client
            .request(builder.body(Body::empty()).unwrap(), budget)
            .await;
        assert!(matches!(result, Err(Http2ClientErrorReason::Request)));
    }
}

#[tokio::test]
async fn clones_share_pending_capacity_and_cancellation_releases_it() {
    let (_listener, _acceptor, client) = fixture(true, true).await;
    let clone = client.clone();
    let budget = RequestTimeout::new(Duration::from_secs(3)).unwrap();
    let request = || Request::post("/rpc").body(Body::empty()).unwrap();
    let reserved = client
        .pending
        .try_acquire_many(u32::try_from(MAX_PENDING_REQUESTS).unwrap())
        .unwrap();
    assert!(matches!(
        clone.request(request(), budget).await,
        Err(Http2ClientErrorReason::Busy)
    ));
    drop(reserved);

    // No server accepts the socket, so the handshake cannot complete.
    let mut pending = Box::pin(clone.request(request(), budget));
    assert!(futures_util::poll!(&mut pending).is_pending());
    assert_eq!(client.pending.available_permits(), MAX_PENDING_REQUESTS - 1);
    drop(pending);
    assert_eq!(client.pending.available_permits(), MAX_PENDING_REQUESTS);
}
