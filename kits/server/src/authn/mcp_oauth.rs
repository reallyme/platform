// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Request-local OAuth resource admission for HTTP MCP servers.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use axum::{Json, Router, middleware};
use buffa_types::sensitive::{Value, value::Kind};
use reallyme_app_kit::adapters::http::{
    BoundedHttpsClient, BoundedHttpsRequest, HttpsExchangeLimits, HttpsMethod, HttpsOrigin,
};
use reallyme_app_kit::mcp_contract::{
    ProtectedResourceMetadata, TokenIntrospection, TokenIntrospectionRequest,
};
use secrecy::{ExposeSecret, SecretString};
use thiserror::Error;
use url::{Position, Url, form_urlencoded};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::http::{ErrorCode, JsonErrorResponse, PublicHttpError};

const MCP: &str = "/mcp";
const METADATA: &str = "/.well-known/oauth-protected-resource/mcp";
const INTROSPECT: &str = "/introspect";
const MAX_SCOPE_BYTES: usize = 1024;
const MAX_SCOPE_NAME_BYTES: usize = 128;
const MAX_OPERATION_SCOPES: usize = 16;
const TOKEN_LIMIT: usize = 4096;
const TIMEOUT: Duration = Duration::from_secs(4);
const MAXIMUM_FORM_BYTES: usize = 16384;
const MAXIMUM_INTROSPECTION_BYTES: usize = 8192;

/// OAuth resource configuration uses a confidential Authn introspection client.
pub struct McpOAuthConfig {
    /// Canonical MCP URL advertised to clients and required as token audience.
    pub resource: Url,
    /// Canonical HTTPS issuer origin without a path or trailing slash.
    pub issuer: String,
    /// Required OAuth scope for this MCP surface.
    pub scope: String,
    /// Authn introspection client identifier.
    pub client_id: String,
    /// Authn introspection client secret.
    pub client_secret: SecretString,
}

/// Subject authenticated by the MCP resource middleware for the current request.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct McpOAuthSubject {
    subject: Zeroizing<String>,
    scopes: Zeroizing<String>,
}

impl McpOAuthSubject {
    /// Returns the issuer-assigned opaque identifier for host grant evaluation.
    pub fn as_str(&self) -> &str {
        &self.subject
    }

    /// Tests one exact scope from this request's introspection response.
    /// The application must also check its own grant for the subject.
    pub fn has_scope(&self, scope: &str) -> bool {
        !scope.is_empty() && self.scopes.split(' ').any(|candidate| candidate == scope)
    }
}

/// Configuration failures contain no input or credential data.
#[derive(Debug, Error)]
#[error("Invalid MCP OAuth resource configuration ({reason:?})")]
pub struct McpOAuthConfigError {
    reason: ConfigReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConfigReason {
    Identifier,
    Url,
    Transport,
}

enum Denial {
    Unauthenticated,
    InsufficientScope,
    OriginRejected,
    Unavailable,
}

/// Stateless MCP resource gate backed by the configured ReallyMe Authn issuer.
pub struct McpOAuth {
    config: McpOAuthConfig,
    operation_scopes: Vec<String>,
    origin: String,
    challenge: HeaderValue,
    scope_challenge: HeaderValue,
    introspection: BoundedHttpsClient,
    limits: HttpsExchangeLimits,
}

impl McpOAuth {
    /// Builds the gate with Platform's pinned, bounded HTTPS transport.
    pub fn new(config: McpOAuthConfig) -> Result<Self, McpOAuthConfigError> {
        Self::build(config, None)
    }

    /// Uses private trust roots supplied by the host for its Authn connection.
    pub fn with_private_roots(
        config: McpOAuthConfig,
        roots: rustls::RootCertStore,
    ) -> Result<Self, McpOAuthConfigError> {
        Self::build(config, Some(roots))
    }

    /// Advertises a supported operation scope without requiring it for
    /// unrelated calls. The application enforces it with `McpOAuthSubject::has_scope`.
    pub fn with_operation_scope(mut self, scope: &str) -> Result<Self, McpOAuthConfigError> {
        if !identifier(scope, MAX_SCOPE_NAME_BYTES)
            || scope == self.config.scope
            || self.operation_scopes.len() >= MAX_OPERATION_SCOPES
            || self.operation_scopes.iter().any(|name| name == scope)
        {
            return Err(McpOAuthConfigError {
                reason: ConfigReason::Identifier,
            });
        }
        self.operation_scopes.push(scope.to_owned());
        Ok(self)
    }

    fn build(
        config: McpOAuthConfig,
        roots: Option<rustls::RootCertStore>,
    ) -> Result<Self, McpOAuthConfigError> {
        let bad_url = || McpOAuthConfigError {
            reason: ConfigReason::Url,
        };
        let bad_transport = |_| McpOAuthConfigError {
            reason: ConfigReason::Transport,
        };
        if !identifier(&config.scope, MAX_SCOPE_NAME_BYTES)
            || !identifier(&config.client_id, 128)
            || config.client_secret.expose_secret().is_empty()
            || config.client_secret.expose_secret().len() > 512
        {
            return Err(McpOAuthConfigError {
                reason: ConfigReason::Identifier,
            });
        }
        let resource = &config.resource;
        if resource.scheme() != "https"
            || resource.path() != MCP
            || resource.host().is_none()
            || !resource.username().is_empty()
            || resource.password().is_some()
            || resource.query().is_some()
            || resource.fragment().is_some()
            || resource.as_str().len() > 512
        {
            return Err(bad_url());
        }
        let issuer = Url::parse(&config.issuer).map_err(|_| bad_url())?;
        if issuer.scheme() != "https"
            || issuer.origin().ascii_serialization() != config.issuer
            || config.issuer.len() > 512
        {
            return Err(bad_url());
        }
        let origin = resource.origin().ascii_serialization();
        let mut challenge = String::from("Bearer resource_metadata=\"");
        challenge.push_str(&origin);
        challenge.push_str(METADATA);
        challenge.push_str("\", scope=\"");
        challenge.push_str(&config.scope);
        challenge.push('"');
        let missing = HeaderValue::from_str(&challenge).map_err(|_| bad_url())?;
        challenge.push_str(", error=\"insufficient_scope\"");
        let insufficient = HeaderValue::from_str(&challenge).map_err(|_| bad_url())?;
        let issuer = HttpsOrigin::new(issuer).map_err(bad_transport)?;
        let introspection = match roots {
            Some(roots) => BoundedHttpsClient::new_with_custom_tls_roots(issuer, roots),
            None => BoundedHttpsClient::new(issuer),
        }
        .map_err(bad_transport)?;
        let limits = HttpsExchangeLimits::new(MAXIMUM_FORM_BYTES, MAXIMUM_INTROSPECTION_BYTES)
            .map_err(bad_transport)?;
        Ok(Self {
            config,
            origin,
            operation_scopes: Vec::new(),
            challenge: missing,
            scope_challenge: insufficient,
            introspection,
            limits,
        })
    }

    pub(crate) fn mount(self, router: Router) -> Router {
        let gate = Arc::new(self);
        router
            .layer(middleware::from_fn_with_state(
                Arc::clone(&gate),
                require_oauth,
            ))
            .route(METADATA, any(resource_metadata).with_state(gate))
    }

    fn valid_origin(&self, request: &Request) -> bool {
        let headers = request.headers();
        let expected = &self.config.resource[Position::BeforeHost..Position::AfterPort];
        let mut hosts = headers.get_all(header::HOST).iter();
        let host = hosts.next();
        let authority = request.uri().authority();
        if hosts.next().is_some()
            || (authority.is_none() && host.is_none())
            || authority.is_some_and(|value| !authority_matches(value.as_str(), expected))
            || host.is_some_and(|value| {
                !value
                    .to_str()
                    .is_ok_and(|value| authority_matches(value, expected))
            })
        {
            return false;
        }
        let mut origins = headers.get_all(header::ORIGIN).iter();
        origins
            .next()
            .is_none_or(|origin| origin.as_bytes() == self.origin.as_bytes())
            && origins.next().is_none()
    }

    async fn authenticate(&self, headers: &HeaderMap) -> Result<McpOAuthSubject, Denial> {
        let token = bearer(headers).ok_or(Denial::Unauthenticated)?;
        let request = TokenIntrospectionRequest {
            token: token.into(),
            token_type_hint: "access_token".into(),
            client_id: self.config.client_id.as_str().into(),
            client_secret: self.config.client_secret.expose_secret().into(),
        };
        // RFC 7662 uses form encoding for the request. Preallocate its bounded
        // worst-case size to keep credentials out of abandoned allocations.
        let form = {
            let mut form =
                form_urlencoded::Serializer::new(String::with_capacity(MAXIMUM_FORM_BYTES));
            form.append_pair("token", request.token.as_str());
            form.append_pair("token_type_hint", request.token_type_hint.as_str());
            form.append_pair("client_id", request.client_id.as_str());
            form.append_pair("client_secret", request.client_secret.as_str());
            Zeroizing::new(form.finish())
        };
        drop(request);
        let envelope = BoundedHttpsRequest::new(
            HttpsMethod::Post,
            INTROSPECT,
            form.as_bytes(),
            TIMEOUT,
            self.limits,
        )
        .and_then(|request| request.with_content_type("application/x-www-form-urlencoded"))
        .and_then(|request| request.with_accept("application/json"))
        .map_err(|_| Denial::Unavailable)?;
        let response = self
            .introspection
            .execute(envelope)
            .await
            .map_err(|_| Denial::Unavailable)?;
        if response.status_code() != 200 || !response.content_type().is_some_and(json_content_type)
        {
            return Err(Denial::Unavailable);
        }
        let result = serde_json::from_slice::<TokenIntrospection>(response.body())
            .map_err(|_| Denial::Unavailable)?;
        self.validate_introspection(result)
    }

    fn validate_introspection(
        &self,
        mut result: TokenIntrospection,
    ) -> Result<McpOAuthSubject, Denial> {
        let audience = result.aud.as_option().and_then(single_audience);
        if result.active != Some(true)
            || result.cnf.as_option().is_some()
            || !result
                .token_type
                .as_ref()
                .is_some_and(|value| value.as_str().eq_ignore_ascii_case("bearer"))
            || audience != Some(self.config.resource.as_str())
        {
            return Err(Denial::Unauthenticated);
        }
        let scopes = result
            .scope
            .take()
            .filter(|value| value.as_str().len() <= MAX_SCOPE_BYTES)
            .ok_or(Denial::InsufficientScope)?
            .into_zeroizing();
        if !scopes.split(' ').any(|scope| scope == self.config.scope) {
            return Err(Denial::InsufficientScope);
        }
        let subject = result
            .sub
            .take()
            .filter(|value| identifier(value.as_str(), 256))
            .ok_or(Denial::Unauthenticated)?
            .into_zeroizing();
        Ok(McpOAuthSubject { subject, scopes })
    }

    fn deny(&self, denial: Denial) -> Response {
        let (code, challenge) = match denial {
            Denial::Unauthenticated => (ErrorCode::Unauthorized, Some(self.challenge.clone())),
            Denial::InsufficientScope => (ErrorCode::Forbidden, Some(self.scope_challenge.clone())),
            Denial::OriginRejected => (ErrorCode::Forbidden, None),
            Denial::Unavailable => (ErrorCode::ServiceUnavailable, None),
        };
        let mut response = oauth_error(code);
        if let Some(challenge) = challenge {
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, challenge);
        }
        response
    }
}

fn identifier(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.len() <= max
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    let mut headers = headers.get_all(header::AUTHORIZATION).iter();
    let (scheme, token) = headers.next()?.to_str().ok()?.split_once(' ')?;
    if headers.next().is_some()
        || !scheme.eq_ignore_ascii_case("Bearer")
        || token.len() > TOKEN_LIMIT
    {
        return None;
    }
    let token = token.trim_start_matches(' ');
    let value = token.trim_end_matches('=');
    (!value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'+' | b'/')
        }))
    .then_some(token)
}

fn authority_matches(actual: &str, expected: &str) -> bool {
    actual
        .strip_suffix(":443")
        .unwrap_or(actual)
        .eq_ignore_ascii_case(expected)
}

fn single_audience(value: &Value) -> Option<&str> {
    match value.kind.as_ref()? {
        Kind::StringValue(value) => Some(value),
        Kind::ListValue(list) => match &*list.values {
            [value] => match value.kind.as_ref()? {
                Kind::StringValue(value) => Some(value),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

fn json_content_type(value: &[u8]) -> bool {
    std::str::from_utf8(value)
        .ok()
        .and_then(|text| text.split(';').next())
        .is_some_and(|media| media.trim().eq_ignore_ascii_case("application/json"))
}

async fn require_oauth(
    State(gate): State<Arc<McpOAuth>>,
    mut request: Request,
    next: Next,
) -> Response {
    if request.uri().path() != MCP {
        return next.run(request).await;
    }
    if !gate.valid_origin(&request) {
        return gate.deny(Denial::OriginRejected);
    }
    match gate.authenticate(request.headers()).await {
        Ok(subject) => {
            // Credentials do not cross into application dispatch.
            request.headers_mut().remove(header::AUTHORIZATION);
            request.extensions_mut().insert(Arc::new(subject));
            no_store(next.run(request).await)
        }
        Err(denial) => gate.deny(denial),
    }
}

async fn resource_metadata(State(gate): State<Arc<McpOAuth>>, request: Request) -> Response {
    if !gate.valid_origin(&request) {
        return gate.deny(Denial::OriginRejected);
    }
    if request.method() != Method::GET {
        let mut response = oauth_error(ErrorCode::MethodNotAllowed);
        response
            .headers_mut()
            .insert(header::ALLOW, HeaderValue::from_static("GET"));
        return response;
    }

    no_store(
        Json(ProtectedResourceMetadata {
            resource: gate.config.resource.as_str().to_owned(),
            authorization_servers: vec![gate.config.issuer.clone()],
            scopes_supported: std::iter::once(&gate.config.scope)
                .chain(&gate.operation_scopes)
                .cloned()
                .collect(),
            bearer_methods_supported: vec!["header".to_owned()],
        })
        .into_response(),
    )
}

fn oauth_error(code: ErrorCode) -> Response {
    no_store(JsonErrorResponse::from_public_error(PublicHttpError::from_code(code)).into_response())
}

fn no_store(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

#[cfg(test)]
#[path = "mcp_oauth_tests.rs"]
mod tests;
