// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use axum::Router;
use serde_json::json;

use super::super::{VERSION_PATH, version_route};
use crate::http::TestServer;
use crate::startup::ServerName;
use crate::version::BuildInfo;

#[tokio::test]
async fn version_route_returns_safe_build_info() {
    let server_name = ServerName::new("reallyme-api").expect("valid server name");
    let build_info = BuildInfo::new(server_name, env!("CARGO_PKG_VERSION"));
    let app = Router::new().route(VERSION_PATH, version_route(build_info.clone()));
    let server = TestServer::new(app);

    let response = server.get(VERSION_PATH).await.expect("HTTP test exchange");
    assert_eq!(response.status_code().as_u16(), 200);
    assert_eq!(
        response
            .json::<serde_json::Value>()
            .expect("valid JSON response"),
        json!({
            "server_name": build_info.server_name(),
            "service_version": build_info.service_version(),
            "git_sha": build_info.git_sha(),
            "build_timestamp": build_info.build_timestamp(),
            "build_profile": build_info.build_profile(),
            "rustc_version": build_info.rustc_version()
        })
    );
}
