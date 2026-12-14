// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::borrow::Cow;
use std::sync::Arc;

use axum::http::request::Parts;
use axum::http::{HeaderValue, Method, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router, extract::Request, extract::State};
use reallyme_server_kit::http::HttpStreamAdmission;
use reallyme_server_kit::runtime::AppHttpMountPath;
use rmcp::ServerHandler;
use rmcp::model::{JsonRpcResponse, JsonRpcVersion2_0, ProtocolVersion, RequestId};
use rmcp::transport::streamable_http_server::session::{
    SessionManager, never::NeverSessionManager,
};
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use serde_json::value::RawValue;
use zeroize::Zeroizing;

use crate::body::{collect, replay};
use crate::error::RequestError;
use crate::headers::McpEndpointPolicy;
use crate::inspect::{McpRequestProfile, common_protocol_version};
use crate::json::{Inspection, InspectionError, inspect};

/// Mount stateless MCP for a host-owned RMCP handler on Server Kit.
///
/// Apply host admission outside this router so it precedes body decoding. RMCP
/// receives the host's HTTP request extensions and provides its usual request ID.
/// The response body remains unpolled for hosts that release replies at write time.
pub fn stateless_mcp_router<H>(
    path: &AppHttpMountPath,
    policy: McpEndpointPolicy,
    handler: H,
) -> Router
where
    H: ServerHandler + Clone + Send + Sync + 'static,
{
    mount(
        path,
        policy,
        handler,
        Arc::new(NeverSessionManager::default()),
        StreamableHttpServerConfig::default()
            .with_legacy_session_mode(false)
            .with_json_response(true),
    )
}

/// Mount the opt-in legacy session profile with a host-owned session manager.
///
/// Protect every method, including GET and DELETE, with host admission. Bind
/// each session to its authenticated owner. Hosts must provide capacity and
/// expiry controls, and use replica affinity or a compatible recovery store.
/// Reconnect and event replay require an appropriate event store. Newer
/// sessionless revisions continue to use RMCP’s stateless exchange.
pub fn stateful_mcp_router<H, M>(
    path: &AppHttpMountPath,
    policy: McpEndpointPolicy,
    handler: H,
    sessions: Arc<M>,
    config: StreamableHttpServerConfig,
) -> Router
where
    H: ServerHandler + Clone + Send + Sync + 'static,
    M: SessionManager,
{
    mount(
        path,
        policy,
        handler,
        sessions,
        config.with_legacy_session_mode(true),
    )
}

fn mount<H, M>(
    path: &AppHttpMountPath,
    policy: McpEndpointPolicy,
    handler: H,
    sessions: Arc<M>,
    config: StreamableHttpServerConfig,
) -> Router
where
    H: ServerHandler + Clone + Send + Sync + 'static,
    M: SessionManager,
{
    let stateful = config.legacy_session_mode;
    // Platform checks exact browser origins, including the no-origins default.
    // Keep RMCP's destination policy active as well.
    let config = config
        .disable_allowed_origins()
        .with_max_request_body_bytes(usize::try_from(policy.limit.bytes()).unwrap_or(0));
    let config = if let Some(hosts) = &policy.hosts {
        config.with_allowed_hosts(hosts.iter().map(axum::http::uri::Authority::as_str))
    } else {
        config.with_allowed_hosts(["localhost", "127.0.0.1", "::1"])
    };
    let service = StreamableHttpService::new(move || Ok(handler.clone()), sessions, config);
    Router::new()
        .route_service(path.as_str(), service)
        .route_layer(middleware::from_fn_with_state((policy, stateful), guard))
}

async fn guard(
    State((policy, stateful)): State<(McpEndpointPolicy, bool)>,
    request: Request,
    next: Next,
) -> Response {
    let response = dispatch(&policy, stateful, request, next).await;
    let (mut parts, body) = response.into_parts();
    parts
        .headers
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Response::from_parts(parts, body)
}

async fn dispatch(
    policy: &McpEndpointPolicy,
    stateful: bool,
    mut request: Request,
    next: Next,
) -> Response {
    if let Err(error) = policy.check(request.method(), request.uri(), request.headers(), stateful) {
        return error.response(None, stateful);
    }
    if request.method() == Method::GET {
        // The transport expects a literal media type. Normalize only after
        // validating the client's complete list and quality weights.
        request.headers_mut().insert(
            header::ACCEPT,
            HeaderValue::from_static("text/event-stream"),
        );
    }
    if request.method() != Method::POST {
        return next.run(request).await;
    }
    let (mut parts, body) = request.into_parts();
    let body = match collect(body, policy.limit, policy.body_read_timeout).await {
        Ok(body) => body,
        Err(error) => return error.response(None, stateful),
    };
    let profile = if stateful {
        McpRequestProfile::Stateful
    } else {
        McpRequestProfile::Stateless
    };
    let protocol = parts
        .headers
        .get("mcp-protocol-version")
        .and_then(|value| value.to_str().ok());
    match inspect(
        &body,
        policy.limit.bytes(),
        profile,
        protocol,
        native_protocol_version,
    ) {
        Ok(Inspection::Request(id)) => {
            // Even a JSON-preferred tool can emit progress and switch to SSE.
            // Reject overload before RMCP can execute the tool or open a session.
            if let Some(admission) = parts.extensions.get::<HttpStreamAdmission>()
                && admission.try_reserve().is_err()
            {
                let Ok(id) = serde_json::from_str::<RequestId>(id.get()) else {
                    return RequestError::InvalidRequest.response(None, stateful);
                };
                return RequestError::Busy.response(Some(id), stateful);
            }
        }
        Ok(Inspection::OneWay) => {}
        Ok(Inspection::InvalidToolArguments(call)) => {
            let allow_hook = !stateful && protocol.is_none_or(common_protocol_version);
            return invalid_arguments_response(policy, &parts, allow_hook, call.id, call.name);
        }
        Err(error) => return inspection_response(stateful, error),
    }
    // RMCP sees canonical transport headers and the original request parts,
    // including the admission state and other metadata inserted by the host.
    parts.headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    parts.headers.insert(
        header::ACCEPT,
        HeaderValue::from_static("application/json, text/event-stream"),
    );
    next.run(Request::from_parts(parts, replay(body))).await
}

fn native_protocol_version(version: &str) -> bool {
    common_protocol_version(version) || version == ProtocolVersion::V_2026_07_28.as_str()
}

fn inspection_response(stateful: bool, error: InspectionError) -> Response {
    let error = match error {
        InspectionError::MalformedJson => RequestError::InvalidJson,
        InspectionError::InvalidEnvelope => RequestError::InvalidRequest,
        InspectionError::ProtocolVersion => RequestError::ProtocolVersion,
        InspectionError::TooLarge => RequestError::BodyLimit,
    };
    error.response(None, stateful)
}

fn invalid_arguments_response(
    policy: &McpEndpointPolicy,
    parts: &Parts,
    allow_hook: bool,
    id: &RawValue,
    name: &RawValue,
) -> Response {
    let Ok(id) = serde_json::from_str::<RequestId>(id.get()) else {
        return RequestError::InvalidRequest.response(None, false);
    };
    if allow_hook && let Some(handler) = &policy.invalid_arguments {
        let Ok(name) = serde_json::from_str::<Cow<'_, str>>(name.get()) else {
            return RequestError::Internal.response(Some(id), false);
        };
        let name = Zeroizing::new(name.into_owned());
        if let Some(result) = handler(parts, &name) {
            if result.is_error != Some(true) {
                return RequestError::Internal.response(Some(id), false);
            }
            return Json(JsonRpcResponse {
                jsonrpc: JsonRpcVersion2_0,
                id,
                result,
            })
            .into_response();
        }
    }
    RequestError::InvalidParams.response(Some(id), false)
}
