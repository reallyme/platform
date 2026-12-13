// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Opt-in local operator access to the native admission configuration and counters.

use std::ffi::OsString;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{DefaultBodyLimit, FromRequest, Json, Request, State};
use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, WWW_AUTHENTICATE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use reallyme_app_kit::http_contract::{
    RateLimitInspectionRequest, RateLimitInspectionResponse, RateLimitInspectionScope,
    RateLimitInspectionTransport,
};
use secrecy::{ExposeSecret, SecretString};
use subtle::ConstantTimeEq;
use thiserror::Error;
use zeroize::Zeroizing;

use crate::config::{
    BindAddress, BodyLimitConfig, ConcurrencyLimitConfigField, CorsConfig, HttpServerConfig,
    RequestBodyLimitBytes, RequestTimeout, RuntimeConcurrencyLimit, TimeoutConfig,
};
use crate::http::{
    ErrorCode, HttpListenerName, HttpListenerVisibility, HttpRateLimitTierName, HttpRoutePrefix,
    HttpRouteVisibility, HttpRouteVisibilityPolicy, HttpRouteVisibilityRule, JsonErrorResponse,
    PublicHttpError,
};
#[cfg(feature = "tonic-grpc")]
use crate::runtime::GrpcServerSpec;
use crate::runtime::{HttpRateLimitScope, HttpServerSpec};
use crate::startup::TaskName;

use super::{RateLimitReader, RateLimitTierSnapshot};

const READ_PATH: &str = "/internal/rate-limits/get";
const INSPECTION_LISTENER: &str = "rate-limit-operations";
const REQUEST_BODY_LIMIT: usize = 512;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_IN_FLIGHT: usize = 8;
const TOKEN_HEX_BYTES: usize = 64;

/// Stable reason for rejecting the opt-in operator listener configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimitInspectionErrorReason {
    /// The bind address and credential must be configured together.
    IncompleteSettings,
    /// The named socket must use a literal loopback address and a nonzero port.
    InvalidBindAddress,
    /// The credential must be a 32-byte value encoded as lowercase hex.
    InvalidCredential,
    /// The built-in operator listener policy could not be constructed.
    ListenerConfiguration,
}

/// Typed and redacted failure to configure rate-limit inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("rate-limit inspection configuration failed: {reason:?}")]
pub struct RateLimitInspectionError {
    reason: RateLimitInspectionErrorReason,
}

impl RateLimitInspectionError {
    /// Returns the stable configuration failure reason.
    pub const fn reason(self) -> RateLimitInspectionErrorReason {
        self.reason
    }
}

/// Collects read-only handles during listener composition and mounts an optional
/// authenticated operator endpoint on a separate loopback socket.
pub struct RateLimitInspection {
    config: Option<InspectionConfig>,
    // The collection only grows while the host composes validated listeners.
    listeners: Vec<(Listener, RateLimitReader)>,
}

struct InspectionConfig {
    bind: BindAddress,
    credential: SecretString,
}

struct ReadState {
    credential: SecretString,
    listeners: Vec<(Listener, RateLimitReader)>,
}

#[derive(PartialEq, Eq)]
enum Listener {
    Http(HttpListenerName),
    Grpc(TaskName),
}

impl RateLimitInspection {
    /// Validates deployment-supplied settings without echoing either value.
    /// With both settings absent no operator listener is opened.
    pub fn from_settings(
        bind: Option<OsString>,
        credential: Option<OsString>,
    ) -> Result<Self, RateLimitInspectionError> {
        let credential = credential.map(parse_credential).transpose()?;
        let config = match (bind, credential) {
            (None, None) => None,
            (Some(bind), Some(credential)) => Some(InspectionConfig {
                bind: parse_bind(bind)?,
                credential,
            }),
            _ => {
                return Err(RateLimitInspectionError {
                    reason: RateLimitInspectionErrorReason::IncompleteSettings,
                });
            }
        };

        Ok(Self {
            config,
            listeners: Vec::new(),
        })
    }

    /// Registers the HTTP listener's actual runtime registry for inspection.
    pub fn observe_http(&mut self, spec: &mut HttpServerSpec) {
        if self.config.is_some() {
            self.listeners.push((
                Listener::Http(spec.name().clone()),
                spec.rate_limit_reader(),
            ));
        }
    }

    /// Registers the gRPC listener's actual runtime registry for inspection.
    #[cfg(feature = "tonic-grpc")]
    pub fn observe_grpc(&mut self, spec: &mut GrpcServerSpec) {
        if self.config.is_some() {
            self.listeners
                .push((Listener::Grpc(spec.task_name()), spec.rate_limit_reader()));
        }
    }

    /// Builds the dedicated loopback listener, if inspection is configured.
    pub fn into_listener(self) -> Result<Option<HttpServerSpec>, RateLimitInspectionError> {
        let Some(config) = self.config else {
            return Ok(None);
        };

        let name = HttpListenerName::new(INSPECTION_LISTENER).map_err(listener_error)?;
        let route_path = HttpRoutePrefix::new(READ_PATH).map_err(listener_error)?;
        let route = HttpRouteVisibilityRule::exact(route_path, HttpRouteVisibility::InternalOnly)
            .with_allowed_listeners(vec![name.clone()]);
        // Standard runtime composition also merges the app router and built-in
        // probes. Only the authenticated inspection route is reachable here.
        let visibility =
            HttpRouteVisibilityPolicy::deny_by_default(vec![route]).map_err(listener_error)?;
        let router = Router::new()
            .route(READ_PATH, post(read_rate_limit))
            .layer(DefaultBodyLimit::max(REQUEST_BODY_LIMIT))
            .with_state(Arc::new(ReadState {
                credential: config.credential,
                listeners: self.listeners,
            }));
        let listener_config = HttpServerConfig::with_concurrency_limit(
            config.bind,
            CorsConfig::no_cors(),
            TimeoutConfig::new(RequestTimeout::new(REQUEST_TIMEOUT).map_err(listener_error)?),
            BodyLimitConfig::new(
                RequestBodyLimitBytes::new(REQUEST_BODY_LIMIT).map_err(listener_error)?,
            ),
            RuntimeConcurrencyLimit::new(
                MAX_IN_FLIGHT,
                ConcurrencyLimitConfigField::HttpInFlightRequests,
            )
            .map_err(listener_error)?,
        );

        Ok(Some(
            HttpServerSpec::with_listener(
                name,
                HttpListenerVisibility::Internal,
                listener_config,
                router,
            )
            .with_route_visibility_policy(visibility),
        ))
    }
}

fn listener_error<E>(_: E) -> RateLimitInspectionError {
    RateLimitInspectionError {
        reason: RateLimitInspectionErrorReason::ListenerConfiguration,
    }
}

fn parse_bind(value: OsString) -> Result<BindAddress, RateLimitInspectionError> {
    value
        .to_str()
        .and_then(|value| value.parse::<SocketAddr>().ok())
        .filter(|address| address.ip().is_loopback())
        .and_then(|address| BindAddress::new(address).ok())
        .ok_or(RateLimitInspectionError {
            reason: RateLimitInspectionErrorReason::InvalidBindAddress,
        })
}

fn parse_credential(value: OsString) -> Result<SecretString, RateLimitInspectionError> {
    let invalid = RateLimitInspectionError {
        reason: RateLimitInspectionErrorReason::InvalidCredential,
    };
    let value = String::from_utf8(value.into_encoded_bytes()).map_err(|error| {
        let _invalid_bytes = Zeroizing::new(error.into_bytes());
        invalid
    })?;
    let credential = SecretString::from(value);
    let encoded = credential.expose_secret().as_bytes();
    if encoded.len() != TOKEN_HEX_BYTES
        || !encoded
            .iter()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
    {
        return Err(invalid);
    }
    Ok(credential)
}

fn snapshot_response(
    snapshot: RateLimitTierSnapshot,
) -> Result<RateLimitInspectionResponse, JsonErrorResponse> {
    let policy = snapshot.policy();
    let scope = match policy.scope() {
        HttpRateLimitScope::PerSource => RateLimitInspectionScope::PerSource,
        HttpRateLimitScope::Shared => RateLimitInspectionScope::Shared,
    };
    Ok(RateLimitInspectionResponse {
        refill_tokens_per_second: Some(policy.refill_tokens_per_second()),
        burst_tokens: Some(policy.burst_tokens()),
        configured_source_capacity: Some(snapshot_count(policy.max_distinct_sources())?),
        effective_source_capacity: Some(snapshot_count(snapshot.effective_source_capacity())?),
        ipv6_source_prefix_len: Some(u32::from(policy.ipv6_source_prefix_len())),
        scope: scope.into(),
        retained_buckets: Some(snapshot_count(snapshot.retained_buckets())?),
        overflow_buckets: Some(snapshot_count(snapshot.overflow_buckets())?),
        ..Default::default()
    })
}

fn snapshot_count(count: usize) -> Result<u32, JsonErrorResponse> {
    u32::try_from(count).map_err(|_| error_response(ErrorCode::ServiceUnavailable))
}

async fn read_rate_limit(State(state): State<Arc<ReadState>>, request: Request) -> Response {
    let response = if authorized(request.headers(), &state.credential) {
        read_authorized(&state, request).await.into_response()
    } else {
        let mut response = error_response(ErrorCode::Unauthorized).into_response();
        response.headers_mut().insert(
            WWW_AUTHENTICATE,
            axum::http::HeaderValue::from_static("Bearer"),
        );
        response
    };

    ([(CACHE_CONTROL, "no-store")], response).into_response()
}

fn authorized(headers: &HeaderMap, credential: &SecretString) -> bool {
    let mut values = headers.get_all(AUTHORIZATION).into_iter();
    let Some(header) = values.next().and_then(|value| value.to_str().ok()) else {
        return false;
    };
    if values.next().is_some() {
        return false;
    }
    let Some((scheme, token)) = header.split_once(' ') else {
        return false;
    };
    scheme.eq_ignore_ascii_case("Bearer")
        && bool::from(
            token
                .as_bytes()
                .ct_eq(credential.expose_secret().as_bytes()),
        )
}

async fn read_authorized(
    state: &ReadState,
    request: Request,
) -> Result<Json<RateLimitInspectionResponse>, JsonErrorResponse> {
    let Json(input) = Json::<RateLimitInspectionRequest>::from_request(request, &())
        .await
        .map_err(|err| {
            error_response(match err.status() {
                StatusCode::PAYLOAD_TOO_LARGE => ErrorCode::PayloadTooLarge,
                StatusCode::UNSUPPORTED_MEDIA_TYPE => ErrorCode::UnsupportedMediaType,
                _ => ErrorCode::BadRequest,
            })
        })?;
    let listener = match input.transport.as_known() {
        Some(RateLimitInspectionTransport::Http) => HttpListenerName::new(input.listener)
            .map(Listener::Http)
            .map_err(|_| error_response(ErrorCode::BadRequest))?,
        Some(RateLimitInspectionTransport::Grpc) => TaskName::new(input.listener)
            .map(Listener::Grpc)
            .map_err(|_| error_response(ErrorCode::BadRequest))?,
        _ => return Err(error_response(ErrorCode::BadRequest)),
    };
    let tier = HttpRateLimitTierName::new(input.tier)
        .map_err(|_| error_response(ErrorCode::BadRequest))?;
    let reader = state
        .listeners
        .iter()
        .find_map(|(name, reader)| (name == &listener).then_some(reader))
        .ok_or_else(|| error_response(ErrorCode::NotFound))?;
    let snapshot = reader
        .read_tier(&tier)
        .map_err(|_| error_response(ErrorCode::ServiceUnavailable))?
        .ok_or_else(|| error_response(ErrorCode::NotFound))?;
    snapshot_response(snapshot).map(Json)
}

fn error_response(code: ErrorCode) -> JsonErrorResponse {
    JsonErrorResponse::from_public_error(PublicHttpError::from_code(code))
}

#[cfg(test)]
#[path = "inspection_tests.rs"]
mod tests;
