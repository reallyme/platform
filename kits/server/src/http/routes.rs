// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use axum::Json;
use axum::Router;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{MethodRouter, get};
use tower_http::catch_panic::CatchPanicLayer;

use crate::config::{HttpRequestLoggingConfig, HttpServerConfig};
use crate::health::{Readiness, liveness_check, readiness_check};
use crate::observability::MetricsExporter;
use crate::version::{BuildInfo, VersionResponse};

use super::content_type::PROMETHEUS_TEXT_CONTENT_TYPE;
use super::cors::cors_layer;
use super::layers::{
    body_limit_layer, concurrency_limit_layer, default_body_limit,
    normalize_http_error_responses_layer, request_id_layer, security_layer, timeout_layer,
    trace_id_layer, trace_layer,
};
use super::response::JsonErrorResponse;

include!("../generated/native/sdk_http_routes.rs");

/// Returns the reusable `/healthz` route.
pub fn healthz_route() -> MethodRouter {
    get(|| async {
        let response = liveness_check();
        (response.http_status_code(), Json(response))
    })
}

/// Returns the reusable `/readyz` route.
pub fn readyz_route(readiness: Readiness) -> MethodRouter {
    get(move || {
        let readiness = readiness.clone();

        async move {
            let response = readiness_check(&readiness);
            (response.http_status_code(), Json(response))
        }
    })
}

/// Returns the reusable `/version` route.
///
/// This route is intended for safe build/version metadata only. The returned
/// `BuildInfo` contract must never grow to include secrets, credentials, raw
/// configuration values, or other sensitive operational state.
pub fn version_route(build_info: BuildInfo) -> MethodRouter {
    get(move || {
        let build_info = build_info.clone();
        async move { (StatusCode::OK, Json(VersionResponse::from(build_info))) }
    })
}

/// Returns the reusable `/metrics` route.
pub fn metrics_route(exporter: MetricsExporter) -> MethodRouter {
    get(move || {
        let exporter = exporter.clone();
        async move {
            (
                [(header::CONTENT_TYPE, PROMETHEUS_TEXT_CONTENT_TYPE)],
                exporter.render(),
            )
        }
    })
}

/// Returns a router that exposes the standard operational HTTP routes.
pub fn operational_routes(
    readiness: Readiness,
    build_info: BuildInfo,
    exporter: MetricsExporter,
) -> Router {
    Router::new()
        .route(HEALTHZ_PATH, healthz_route())
        .route(READYZ_PATH, readyz_route(readiness))
        .route(VERSION_PATH, version_route(build_info))
        .route(METRICS_PATH, metrics_route(exporter))
}

/// Applies the standard HTTP router layers used across services.
///
/// # Examples
///
/// ```rust
/// use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
/// use std::time::Duration;
///
/// use axum::Router;
/// use reallyme_server_kit::config::{
///     BindAddress, BodyLimitConfig, CorsConfig, HttpServerConfig, RequestBodyLimitBytes,
///     RequestTimeout, TimeoutConfig,
/// };
/// use reallyme_server_kit::http::{
///     apply_standard_router_layers, timeout_layer,
/// };
///
/// let bind_address =
///     BindAddress::new(SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 8080)))?;
/// let timeout = TimeoutConfig::new(RequestTimeout::new(Duration::from_secs(2))?);
/// let body_limit = BodyLimitConfig::new(RequestBodyLimitBytes::new(1024 * 1024)?);
/// let config = HttpServerConfig::new(bind_address, CorsConfig::no_cors(), timeout, body_limit);
///
/// let _router: Router<()> = apply_standard_router_layers(Router::new(), &config);
///
/// let _timeout = timeout_layer(&config);
/// # Ok::<(), reallyme_server_kit::config::ConfigError>(())
/// ```
pub fn apply_standard_router_layers<S>(router: Router<S>, config: &HttpServerConfig) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    apply_standard_router_layers_with_request_logging(
        router,
        config,
        HttpRequestLoggingConfig::defaults(),
    )
}

/// Applies the standard HTTP router layers used across services with explicit
/// request-completion logging behavior.
pub fn apply_standard_router_layers_with_request_logging<S>(
    router: Router<S>,
    config: &HttpServerConfig,
    request_logging: HttpRequestLoggingConfig,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let router = match cors_layer(config) {
        Some(layer) => router.layer(layer),
        None => router,
    };
    apply_request_observability(apply_standard_http_guards(router, config), request_logging)
}

pub(crate) fn apply_standard_http_guards<S>(
    router: Router<S>,
    config: &HttpServerConfig,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router
        // Catch app panics at the transport boundary so callers receive the
        // stable envelope and trace metrics observe the resulting 500.
        .layer(CatchPanicLayer::custom(|_panic| {
            JsonErrorResponse::internal_server_error().into_response()
        }))
        .layer(body_limit_layer(config))
        .layer(normalize_http_error_responses_layer())
        .layer(default_body_limit(config))
        .layer(timeout_layer(config))
        .layer(concurrency_limit_layer(config))
        .layer(security_layer(config.security()))
}

pub(crate) fn apply_request_observability<S>(
    router: Router<S>,
    request_logging: HttpRequestLoggingConfig,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    // Observe the final response while still receiving the generated IDs below.
    router
        .layer(trace_layer(request_logging))
        .layer(trace_id_layer())
        .layer(request_id_layer())
}

#[cfg(test)]
mod tests;
