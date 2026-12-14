// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::security_layer;
use crate::config::{
    HttpHeaderBytesLimit, HttpHeaderCountLimit, HttpHeaderLimitConfig, HttpSecurityConfig,
};
use axum::body::Body;
use axum::http::{Request, Response, StatusCode};
use std::convert::Infallible;
use tower::{Layer, ServiceExt, service_fn};

#[tokio::test]
async fn proxy_header_bytes_are_counted_before_the_headers_are_stripped() {
    let limits = HttpHeaderLimitConfig::new(
        HttpHeaderCountLimit::new(16).expect("count"),
        HttpHeaderBytesLimit::new(1024).expect("bytes"),
    );
    let config = HttpSecurityConfig::default().with_header_limits(limits);
    let service = security_layer(&config).layer(service_fn(|_: Request<Body>| async {
        Ok::<_, Infallible>(Response::new(Body::empty()))
    }));
    let request = Request::builder()
        .uri("/hello")
        .header("x-forwarded-for", "x".repeat(1025))
        .body(Body::empty())
        .expect("request");
    let response = service.oneshot(request).await.expect("infallible");
    assert_eq!(
        response.status(),
        StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE
    );
}

#[tokio::test]
async fn authority_without_host_still_requires_valid_syntax() {
    for version in [axum::http::Version::HTTP_2, axum::http::Version::HTTP_3] {
        for (uri, expected) in [
            ("https://localhost:8443/", StatusCode::OK),
            ("https://localhost:0/", StatusCode::BAD_REQUEST),
            ("https://user@localhost/", StatusCode::BAD_REQUEST),
        ] {
            let service = security_layer(&HttpSecurityConfig::secure_defaults()).layer(service_fn(
                |_: Request<Body>| async { Ok::<_, Infallible>(Response::new(Body::empty())) },
            ));
            let request = Request::builder()
                .version(version)
                .uri(uri)
                .body(Body::empty())
                .unwrap();
            let response = service.oneshot(request).await.unwrap();
            assert_eq!(response.status(), expected, "{version:?} {uri}");
        }
    }
}
