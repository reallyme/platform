// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::{HeaderValue, Request, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use tower::ServiceExt;

use super::map_listener_responses;
use crate::config::{
    BindAddress, BodyLimitConfig, CorsConfig, HttpServerConfig, RequestBodyLimitBytes,
    RequestTimeout, TimeoutConfig,
};
use crate::http::apply_standard_router_layers;

fn guarded_router() -> Router {
    let config = HttpServerConfig::new(
        BindAddress::new("127.0.0.1:8080".parse().expect("socket")).expect("bind address"),
        CorsConfig::no_cors(),
        TimeoutConfig::new(RequestTimeout::new(Duration::from_millis(10)).expect("timeout")),
        BodyLimitConfig::new(RequestBodyLimitBytes::new(4).expect("body limit")),
    );
    apply_standard_router_layers(
        Router::new()
            .route("/v1/body", post(|body: Bytes| async move { body }))
            .route(
                "/v1/slow",
                get(|| async {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }),
            ),
        &config,
    )
}

#[tokio::test]
async fn protocol_response_mapper_runs_after_outer_body_and_timeout_guards() {
    let mapper = Arc::new(|path: &str, response: axum::response::Response| {
        assert!(path.starts_with("/v1/"));
        let status = response.status();
        assert!(status.is_client_error() || status.is_server_error());
        // The generic kit has no application schemas: the owner supplies its bytes.
        (
            status,
            [("content-type", "application/x-protobuf")],
            vec![8, 1],
        )
            .into_response()
    });
    let router = map_listener_responses(guarded_router(), Some(mapper));
    let request = Request::post("/v1/body")
        .header(header::HOST, "localhost")
        .header(header::CONTENT_LENGTH, "5")
        .body(Body::from("12345"))
        .expect("request");
    let response = router
        .clone()
        .oneshot(request)
        .await
        .expect("body rejection");
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        to_bytes(response.into_body(), 2).await.expect("body"),
        &[8, 1][..]
    );

    let request = Request::get("/v1/slow")
        .header(header::HOST, "localhost")
        .body(Body::empty())
        .expect("request");
    let response = router.oneshot(request).await.expect("timeout rejection");
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        to_bytes(response.into_body(), 2).await.expect("body"),
        &[8, 1][..]
    );
}

#[tokio::test]
async fn absent_response_mapper_preserves_existing_json_guard_failures() {
    let request = Request::post("/v1/body")
        .header(header::HOST, "localhost")
        .header(header::CONTENT_LENGTH, "5")
        .body(Body::from("12345"))
        .expect("request");
    let response = map_listener_responses(guarded_router(), None)
        .oneshot(request)
        .await
        .expect("body rejection");
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
}

#[tokio::test]
async fn response_mapping_preserves_http_status_and_existing_admission_headers() {
    let router = Router::new().route(
        "/protected",
        get(|| async {
            let mut response = (StatusCode::UNAUTHORIZED, "challenge").into_response();
            let headers = response.headers_mut();
            headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            headers.insert(header::RETRY_AFTER, HeaderValue::from_static("30"));
            for value in ["Bearer", "Basic realm=fixture"] {
                headers.append(header::WWW_AUTHENTICATE, HeaderValue::from_static(value));
            }
            response
        }),
    );
    let mapper = Arc::new(|_: &str, _: axum::response::Response| {
        (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "application/proto"),
                (header::CACHE_CONTROL, "public"),
            ],
            vec![8, 1],
        )
            .into_response()
    });
    let response = map_listener_responses(router, Some(mapper))
        .oneshot(
            Request::get("/protected")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/proto"
    );
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    assert_eq!(response.headers()[header::RETRY_AFTER], "30");
    let challenges: Vec<_> = response
        .headers()
        .get_all(header::WWW_AUTHENTICATE)
        .iter()
        .collect();
    assert_eq!(challenges, &["Bearer", "Basic realm=fixture"]);
}
