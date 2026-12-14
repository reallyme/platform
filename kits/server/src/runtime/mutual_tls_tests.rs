// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{net::SocketAddr, sync::Arc};

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode},
    routing::get,
};
use tower::Service;

use super::VerifiedClientCertificate;
use crate::{
    config::{
        HostAuthorityPolicy, HttpSecurityConfig, OperationalRouteAccess, SecurityHeadersConfig,
        TrustedProxyHeaders, TrustedProxyRange, TrustedProxyRequestMetadataConfig,
    },
    http::security_layer,
};

#[tokio::test]
async fn proxy_certificate_does_not_override_the_forwarded_scheme() {
    let proxy = rcgen::generate_simple_self_signed(vec!["proxy.test".to_owned()]).unwrap();
    let peer = VerifiedClientCertificate(Arc::new(proxy.cert.der().clone()));
    let address = SocketAddr::from(([10, 1, 2, 3], 40000));
    let config = HttpSecurityConfig::new(
        SecurityHeadersConfig::secure_defaults(),
        HostAuthorityPolicy::allow_any(),
        TrustedProxyHeaders::trust_configured_proxies(vec![
            TrustedProxyRange::parse("10.0.0.0/8").unwrap(),
        ])
        .unwrap(),
        TrustedProxyRequestMetadataConfig::new(true, true, true, true, true),
        OperationalRouteAccess::Public,
    );
    let mut router = Router::new()
        .route("/", get(|| async { StatusCode::NO_CONTENT }))
        .layer(security_layer(&config));
    for (scheme, expected) in [
        ("https", StatusCode::NO_CONTENT),
        ("http", StatusCode::BAD_REQUEST),
    ] {
        let mut request = Request::builder()
            .header("host", "app.test")
            .header("x-forwarded-for", "203.0.113.1")
            .header("x-forwarded-proto", scheme)
            .extension(ConnectInfo(address))
            .body(Body::empty())
            .unwrap();
        peer.clone().attach(request.extensions_mut());
        assert_eq!(router.call(request).await.unwrap().status(), expected);
    }
}
