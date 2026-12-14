// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{HttpServePolicy, serve_http, test_policy};
use crate::{
    config::{
        HostAuthorityPolicy, HttpSecurityConfig, OperationalRouteAccess, SecurityHeadersConfig,
        TrustedProxyHeaders, TrustedProxyRequestMetadataConfig,
    },
    http::{ExternalRequestOrigin, VerifiedTransportSecurity, security_layer},
    runtime::{ListenerMutualTls, VerifiedClientCertificate},
    task::ShutdownController,
    webhook::{WebhookEncoding, WebhookEndpoint},
};
use axum::{Extension, Router, body::Bytes, routing::post};
use rustls::{
    RootCertStore,
    pki_types::{CertificateDer, PrivateKeyDer},
};
use std::{net::Ipv4Addr, sync::Arc, time::Duration};
use tokio::net::TcpListener;
use zeroize::Zeroizing;

async fn provision() -> (
    TcpListener,
    HttpServePolicy,
    WebhookEndpoint,
    CertificateDer<'static>,
) {
    #[allow(deprecated, reason = "Choose the explicitly enabled provider.")]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let receiver = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    let sender = rcgen::generate_simple_self_signed(vec!["sender.test".to_owned()]).unwrap();
    let mut server_roots = RootCertStore::empty();
    server_roots.add(receiver.cert.der().clone()).unwrap();
    let mut sender_roots = RootCertStore::empty();
    sender_roots.add(sender.cert.der().clone()).unwrap();

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let mut policy = test_policy(TrustedProxyHeaders::ignore_all());
    policy.tls = Some(
        ListenerMutualTls::new(
            provider.clone(),
            sender_roots,
            vec![receiver.cert.der().clone()],
            PrivateKeyDer::try_from(receiver.signing_key.serialize_der()).unwrap(),
        )
        .unwrap()
        .into(),
    );
    let endpoint = WebhookEndpoint::new(
        listener.local_addr().unwrap(),
        "localhost".try_into().unwrap(),
        provider,
        server_roots,
        vec![sender.cert.der().clone()],
        PrivateKeyDer::try_from(sender.signing_key.serialize_der()).unwrap(),
    )
    .unwrap();
    (listener, policy, endpoint, sender.cert.der().clone())
}

#[tokio::test]
async fn listener_attaches_the_verified_leaf_to_the_callback() {
    const PATH: &str = "/test.v1.Webhook/Notify";
    let (listener, policy, endpoint, expected) = provision().await;
    let security = HttpSecurityConfig::new(
        SecurityHeadersConfig::secure_defaults(),
        HostAuthorityPolicy::allow_any(),
        TrustedProxyHeaders::ignore_all(),
        TrustedProxyRequestMetadataConfig::new(false, false, true, true, true),
        OperationalRouteAccess::Public,
    );
    let router = Router::new()
        .route(
            PATH,
            post(
                move |Extension(peer): Extension<VerifiedClientCertificate>,
                      Extension(security): Extension<VerifiedTransportSecurity>,
                      Extension(origin): Extension<ExternalRequestOrigin>,
                      data: Bytes| async move {
                    assert!(security.is_mutual_tls_verified());
                    assert!(origin.proto().is_https());
                    assert_eq!(peer.leaf(), &expected);
                    assert_eq!(data, "{}");
                    axum::Json(serde_json::json!({"ok":true}))
                },
            ),
        )
        .layer(security_layer(&security));
    let controller = ShutdownController::new();
    let serve = serve_http(listener, router, policy, controller.token());
    let send = endpoint.deliver(PATH, WebhookEncoding::Json, Zeroizing::new(b"{}".to_vec()));
    tokio::select! {
        _ = serve => panic!("listener exited before callback"),
        ack = tokio::time::timeout(Duration::from_secs(7), send) => {
            assert_eq!(ack.unwrap().unwrap(), r#"{"ok":true}"#);
        }
    }
}

#[tokio::test]
async fn private_relay_selects_independent_destinations_by_verified_peer_and_method() {
    use crate::{
        http::{HttpListenerName, HttpListenerVisibility, listener_identity_layer},
        webhook::{WebhookDirectory, WebhookErrorReason, relay_route},
    };
    use std::sync::atomic::{AtomicUsize, Ordering};

    const STOCK: &str = "/inventory.v1.Callback/StockChanged";
    const REPORT: &str = "/reports.v1.Callback/ReportReady";
    const REVOKED: &str = "/inventory.v1.Callback/Alert";
    let (relay, policy, worker, expected) = provision().await;
    let (stock, stock_policy, a, _) = provision().await;
    let (reports, reports_policy, b, _) = provision().await;
    let (a, b) = (Arc::new(a), Arc::new(b));
    let checks = Arc::new(AtomicUsize::new(0));
    let lookups = Arc::clone(&checks);
    let directory: WebhookDirectory = Arc::new(move |peer, method| {
        assert_eq!(peer.leaf(), &expected);
        match method {
            STOCK => Some(a.clone()),
            REPORT => Some(b.clone()),
            REVOKED if lookups.fetch_add(1, Ordering::Relaxed) == 0 => Some(a.clone()),
            _ => None,
        }
    });
    let routes = Router::new()
        .route(STOCK, relay_route(STOCK, directory.clone()))
        .route(REPORT, relay_route(REPORT, directory.clone()))
        .route(REVOKED, relay_route(REVOKED, directory))
        .layer(listener_identity_layer(
            HttpListenerName::new("dispatch").unwrap(),
            HttpListenerVisibility::Internal,
            relay.local_addr().unwrap(),
        ));
    let stock_routes = Router::new().route(
        STOCK,
        post(|data: Bytes| async move {
            assert_eq!(data, "{}");
            axum::Json(serde_json::json!({"stock":true}))
        }),
    );
    let report_routes = Router::new().route(
        REPORT,
        post(|data: Bytes| async move {
            assert_eq!(&data[..], &[8, 1]);
            ([("content-type", "application/proto")], vec![8, 2])
        }),
    );

    let shutdown = ShutdownController::new();
    let send = async {
        let ack = worker
            .deliver(STOCK, WebhookEncoding::Json, Zeroizing::new(b"{}".to_vec()))
            .await
            .unwrap();
        assert_eq!(ack, r#"{"stock":true}"#);
        let ack = worker
            .deliver(
                REPORT,
                WebhookEncoding::Protobuf,
                Zeroizing::new(vec![8, 1]),
            )
            .await
            .unwrap();
        assert_eq!(&ack[..], &[8, 2]);
        let result = worker
            .deliver(
                REVOKED,
                WebhookEncoding::Json,
                Zeroizing::new(b"{}".to_vec()),
            )
            .await;
        assert_eq!(result, Err(WebhookErrorReason::Response));
        assert_eq!(checks.load(Ordering::Relaxed), 2);
    };
    tokio::select! {
        _ = serve_http(relay, routes, policy, shutdown.token()) => panic!("relay stopped"),
        _ = serve_http(stock, stock_routes, stock_policy, shutdown.token()) => panic!("stock listener stopped"),
        _ = serve_http(reports, report_routes, reports_policy, shutdown.token()) => panic!("report listener stopped"),
        result = tokio::time::timeout(Duration::from_secs(7), send) => result.unwrap(),
    }
}
