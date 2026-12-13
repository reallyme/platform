// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use axum::Router;
use serde_json::json;

use super::super::{HEALTHZ_PATH, READYZ_PATH, healthz_route, readyz_route};
use crate::http::TestServer;

#[tokio::test]
async fn health_and_ready_routes_return_stable_responses() {
    let readiness = crate::health::Readiness::new();
    let app = Router::new()
        .route(HEALTHZ_PATH, healthz_route())
        .route(READYZ_PATH, readyz_route(readiness.clone()));
    let server = TestServer::new(app);

    let healthz = server.get(HEALTHZ_PATH).await.expect("HTTP test exchange");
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

    let readyz_initial = server.get(READYZ_PATH).await.expect("HTTP test exchange");
    assert_eq!(readyz_initial.status_code().as_u16(), 503);
    assert_eq!(
        readyz_initial
            .json::<serde_json::Value>()
            .expect("valid JSON response"),
        json!({
            "kind": "readiness",
            "status": "not_serving",
            "readiness": "not_ready"
        })
    );

    readiness.mark_ready();

    let readyz_ready = server.get(READYZ_PATH).await.expect("HTTP test exchange");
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

    readiness.set_app_health(false);
    let app_not_ready = server.get(READYZ_PATH).await.expect("HTTP test exchange");
    assert_eq!(app_not_ready.status_code().as_u16(), 503);
    readiness.set_app_health(true);
    assert_eq!(
        server
            .get(READYZ_PATH)
            .await
            .expect("HTTP test exchange")
            .status_code()
            .as_u16(),
        200
    );
}
