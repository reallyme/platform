// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Compose listener guards before applying an optional protocol response mapper.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::middleware::{Next, from_fn};
use axum::response::Response;

use crate::health::Readiness;
use crate::http::response_admission::add_terminal_response_admission;
use crate::http::{
    X_REQUEST_ID, X_TRACE_ID, apply_request_observability, apply_standard_http_guards, cors_layer,
    listener_identity_layer, operational_routes, request_id_from_extensions,
    route_visibility_layer_with_rate_limit_registry, trace_id_from_extensions,
};
use crate::runtime::http::{HttpServerSpec, ResponseMapper};
use crate::runtime::rate_limit::RateLimitRegistry;
use crate::version::BuildInfo;

pub(super) fn build_runtime_http_router(
    http_server: HttpServerSpec,
    request_logging: crate::config::HttpRequestLoggingConfig,
    readiness: Readiness,
    build_info: BuildInfo,
    metrics: crate::observability::MetricsExporter,
    rate_limit_registry: Arc<RateLimitRegistry>,
    app_router: Router,
) -> Router {
    let response_mapper = http_server.response_mapper();
    let response_admission = http_server.response_admission();
    let config = http_server.config().clone();
    let local_socket_addr = config.bind_address().as_socket_addr();
    let listener_name = http_server.name().clone();
    let visibility = http_server.visibility();
    let route_visibility_policy = http_server.route_visibility_policy().clone();
    let listener_rate_limit_tier = http_server.rate_limit_tier().cloned();
    let router = operational_routes(readiness, build_info, metrics)
        .merge(app_router)
        .merge(http_server.into_router());

    let router = match cors_layer(&config) {
        Some(layer) => router.layer(layer),
        None => router,
    };
    let router = apply_standard_http_guards(
        router.layer(route_visibility_layer_with_rate_limit_registry(
            listener_name.clone(),
            visibility.clone(),
            listener_rate_limit_tier,
            rate_limit_registry,
            &route_visibility_policy,
        )),
        &config,
    );
    let listener = listener_identity_layer(listener_name, visibility, local_socket_addr);
    if response_admission.is_none() {
        return map_listener_responses(
            apply_request_observability(router, request_logging).layer(listener),
            response_mapper,
        );
    }

    // The selected reply must be visible to the same access trace as router
    // rejections. Copy the already-minted IDs onto the response before the
    // mapper and admission select it so those boundaries also see trusted IDs.
    let router = router.layer(from_fn(correlate_response));
    let router = add_terminal_response_admission(
        map_listener_responses(router, response_mapper),
        response_admission,
        config.timeout().request_timeout().as_duration(),
    );
    apply_request_observability(router, request_logging).layer(listener)
}

async fn correlate_response(request: Request, next: Next) -> Response {
    let request_id = request_id_from_extensions(request.extensions());
    let trace_id = trace_id_from_extensions(request.extensions());
    let mut response = next.run(request).await;
    if let Some(id) = request_id
        && let Ok(value) = id.to_header_value()
    {
        response.headers_mut().insert(X_REQUEST_ID, value);
        response.extensions_mut().insert(id);
    }
    if let Some(id) = trace_id
        && let Ok(value) = id.to_header_value()
    {
        response.headers_mut().insert(X_TRACE_ID, value);
        response.extensions_mut().insert(id);
    }
    response
}

fn map_listener_responses(router: Router, response_mapper: Option<ResponseMapper>) -> Router {
    match response_mapper {
        Some(mapper) => router.layer(from_fn(move |request: Request<Body>, next: Next| {
            let mapper = Arc::clone(&mapper);
            async move {
                // Cloning the URI retains bounded framework ownership without copying
                // an attacker-controlled path before the listener's input guards run.
                let uri = request.uri().clone();
                map_response(&mapper, uri.path(), next.run(request).await)
            }
        })),
        None => router,
    }
}

fn map_response(mapper: &ResponseMapper, path: &str, response: Response) -> Response {
    let status = response.status();
    let headers = response.headers().clone();
    let mut mapped = mapper(path, response);
    *mapped.status_mut() = status;

    // The protocol owns the representation. The listener owns the original
    // status and all metadata independent of the body, including challenges,
    // visibility and rate-limit headers, cache policy, and cookies.
    for name in headers.keys().filter(|name| {
        !matches!(
            name.as_str(),
            "content-type"
                | "content-length"
                | "content-encoding"
                | "content-language"
                | "content-location"
                | "content-disposition"
                | "content-range"
                | "content-digest"
                | "repr-digest"
                | "digest"
                | "etag"
                | "last-modified"
                | "trailer"
                | "transfer-encoding"
        )
    }) {
        mapped.headers_mut().remove(name);
        for value in headers.get_all(name) {
            mapped.headers_mut().append(name, value.clone());
        }
    }
    mapped
}

#[cfg(test)]
#[path = "compose_http_router_tests.rs"]
mod tests;
