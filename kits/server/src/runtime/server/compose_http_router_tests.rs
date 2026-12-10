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

#[tokio::test]
async fn terminal_admission_preserves_listener_ids_and_logs_the_selected_status_once() {
    use crate::config::HttpRequestLoggingConfig;
    use crate::http::response_admission::add_terminal_response_admission;
    use crate::http::{
        HttpResponseAdmission, HttpResponseAdmissionJob, apply_request_observability,
    };

    let router = Router::new().route(
        "/wallet",
        post(|request: Request<Body>| async move {
            assert_eq!(request.extensions().get::<u16>(), Some(&23));
            let mut fallback = (
                StatusCode::SERVICE_UNAVAILABLE,
                [("content-type", "application/proto")],
                vec![8, 2],
            )
                .into_response();
            fallback.extensions_mut().insert(23_u16);
            fallback
                .headers_mut()
                .insert("x-trace-id", HeaderValue::from_static("outer-trace"));
            fallback
        }),
    );
    let mapped = map_listener_responses(
        router.layer(axum::middleware::from_fn(super::correlate_response)),
        Some(Arc::new(|_, response| {
            assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
            assert!(response.headers().contains_key("x-request-id"));
            assert_ne!(response.headers()["x-trace-id"], "outer-trace");
            response
        })),
    );
    let server = add_terminal_response_admission(
        mapped,
        Some(Arc::new(|request| {
            request.extensions_mut().insert(23_u16);
            Some(HttpResponseAdmission::new(|extensions| {
                let token = extensions.remove::<u16>()?;
                (token == 23).then(|| {
                    HttpResponseAdmissionJob::new(|writer| async move {
                        let mut accepted =
                            axum::response::Response::new(Bytes::from_static(&[8, 1]));
                        accepted.headers_mut().insert(
                            header::CONTENT_TYPE,
                            HeaderValue::from_static("application/proto"),
                        );
                        writer.accept(accepted).expect("transport ownership");
                        None
                    })
                })
            }))
        })),
        Duration::from_secs(1),
    );
    let server = apply_request_observability(server, HttpRequestLoggingConfig::defaults());
    let output = Arc::new(std::sync::Mutex::new(Vec::new()));
    let logs = Arc::clone(&output);
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || CapturedLog(Arc::clone(&logs)))
        .finish();
    let _subscriber = tracing::subscriber::set_default(subscriber);
    let request = Request::post("/wallet")
        .body(Body::empty())
        .expect("request");
    let response = server.oneshot(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.headers().contains_key("x-request-id"));
    assert_ne!(response.headers()["x-trace-id"], "outer-trace");
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/proto"
    );
    assert_eq!(
        to_bytes(response.into_body(), 2).await.expect("body"),
        &[8, 1][..]
    );
    let logs = output.lock().expect("logs");
    let logs = std::str::from_utf8(&logs).expect("log text");
    assert_eq!(logs.matches("http request completed").count(), 1, "{logs}");
    assert!(logs.contains("http.status_code=200"), "{logs}");
    assert!(!logs.contains("http.status_code=503"), "{logs}");
}

struct CapturedLog(Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for CapturedLog {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("log sink").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
