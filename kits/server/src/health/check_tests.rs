// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "testing")]

use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::routing::get;
use serde_json::json;

use super::{liveness_check, readiness_check};
use crate::health::{Readiness, ReadinessState};
use crate::http::TestServer;

async fn healthz_route() -> (axum::http::StatusCode, Json<crate::health::HealthResponse>) {
    let response = liveness_check();
    (response.http_status_code(), Json(response))
}

async fn readyz_route(
    State(readiness): State<Readiness>,
) -> (axum::http::StatusCode, Json<crate::health::HealthResponse>) {
    let response = readiness_check(&readiness);
    (response.http_status_code(), Json(response))
}

#[test]
fn readiness_check_uses_current_readiness_state() {
    let readiness = Readiness::new();
    let initial = readiness_check(&readiness);

    assert_eq!(initial.readiness, Some(ReadinessState::NotReady));

    readiness.mark_ready();
    let ready = readiness_check(&readiness);

    assert_eq!(ready.readiness, Some(ReadinessState::Ready));
}

#[tokio::test]
async fn healthz_and_readyz_map_to_expected_http_statuses() {
    let readiness = Readiness::new();
    let app = Router::new()
        .route("/healthz", get(healthz_route))
        .route("/readyz", get(readyz_route))
        .with_state(readiness.clone());
    let server = TestServer::new(app);

    let healthz = server.get("/healthz").await.expect("HTTP test exchange");
    assert_eq!(healthz.status_code().as_u16(), 200);
    assert_eq!(
        healthz
            .json::<serde_json::Value>()
            .expect("valid JSON response"),
        json!({
            "kind": "liveness",
            "status": "serving",
            "liveness": "live"
        })
    );

    let readyz_not_ready = server.get("/readyz").await.expect("HTTP test exchange");
    assert_eq!(readyz_not_ready.status_code().as_u16(), 503);
    assert_eq!(
        readyz_not_ready
            .json::<serde_json::Value>()
            .expect("valid JSON response"),
        json!({
            "kind": "readiness",
            "status": "not_serving",
            "readiness": "not_ready"
        })
    );

    readiness.mark_ready();

    let readyz_ready = server.get("/readyz").await.expect("HTTP test exchange");
    assert_eq!(readyz_ready.status_code().as_u16(), 200);
    assert_eq!(
        readyz_ready
            .json::<serde_json::Value>()
            .expect("valid JSON response"),
        json!({
            "kind": "readiness",
            "status": "serving",
            "readiness": "ready"
        })
    );
}
