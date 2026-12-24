// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, HeaderValue, Request, StatusCode, Version, header};
use axum::routing::{get, post};
use reallyme_app_kit::http_contract::{HttpErrorCode, HttpErrorEnvelope};
use reallyme_app_kit::mcp_contract::{ProtectedResourceMetadata, TokenIntrospection};
use secrecy::SecretString;
use tower::ServiceExt;
use url::Url;

use super::{Denial, MCP, METADATA, McpOAuth, McpOAuthConfig, bearer};

const ISSUER: &str = "https://auth.example";
const RESOURCE: &str = "https://api.example/mcp";
const ACTIVE: &str = r#"{
    "active":true,"token_type":"Bearer","sub":"fixture-subject","scope":"openid verifier.read",
    "aud":"https://api.example/mcp","iss":"https://auth.example","exp":0
}"#;

fn gate() -> McpOAuth {
    McpOAuth::new(McpOAuthConfig {
        resource: Url::parse(RESOURCE).expect("resource"),
        issuer: ISSUER.to_owned(),
        scope: "verifier.read".to_owned(),
        client_id: "fixture_inspector".to_owned(),
        client_secret: SecretString::from("fixture_secret"),
    })
    .expect("gate")
}

fn decode(input: &str) -> TokenIntrospection {
    super::decode_introspection(input.as_bytes())
        .ok()
        .expect("OAuth fixture")
}

#[test]
fn validates_active_resource_bound_bearer_and_scope() {
    let gate = gate();
    let subject = gate
        .validate_introspection(decode(ACTIVE))
        .ok()
        .expect("subject");
    assert_eq!(subject.as_str(), "fixture-subject");

    assert!(subject.has_scope("verifier.read"));
    assert!(!subject.has_scope("verifier"));
    assert!(!subject.has_scope("vp.session.create"));
    assert!(!subject.has_scope(""));
    let extended = ACTIVE.replace("openid", "vp.session.create");
    let writer = gate
        .validate_introspection(decode(&extended))
        .ok()
        .expect("writer");
    assert!(writer.has_scope("vp.session.create"));
    assert!(!writer.has_scope("vp.session.create verifier.read"));
    let only_operation = ACTIVE.replace("verifier.read", "vp.session.create");
    assert!(matches!(
        gate.validate_introspection(decode(&only_operation)),
        Err(Denial::InsufficientScope)
    ));

    let array = ACTIVE.replace(
        r#""https://api.example/mcp""#,
        r#"["https://api.example/mcp"]"#,
    );
    assert!(gate.validate_introspection(decode(&array)).is_ok());

    for (from, to) in [
        ("\"active\":true", "\"active\":false"),
        ("\"active\":true,", ""),
        ("Bearer", "DPoP"),
        ("fixture-subject", "invalid subject"),
        (RESOURCE, "https://other.example/mcp"),
        (
            r#""https://api.example/mcp""#,
            r#"["https://api.example/mcp","https://other.example/mcp"]"#,
        ),
        (r#""exp":0"#, r#""cnf":{"jkt":"fixture"}"#),
        (r#""exp":0"#, r#""cnf":null"#),
    ] {
        let candidate = ACTIVE.replace(from, to);
        assert!(
            matches!(
                gate.validate_introspection(decode(&candidate)),
                Err(Denial::Unauthenticated)
            ),
            "variant {from}"
        );
    }
    let denied = ACTIVE.replace("verifier.read", "verifier.reading");
    assert!(matches!(
        gate.validate_introspection(decode(&denied)),
        Err(Denial::InsufficientScope)
    ));
}

#[test]
fn accepts_opaque_bearer_and_rejects_duplicate_and_malformed_headers() {
    let mut headers = HeaderMap::new();
    headers.append(
        header::AUTHORIZATION,
        HeaderValue::from_static("Bearer  A+/="),
    );
    assert_eq!(bearer(&headers), Some("A+/="));
    headers.append(header::AUTHORIZATION, HeaderValue::from_static("Bearer B"));
    assert!(bearer(&headers).is_none());
    headers.insert(
        header::AUTHORIZATION,
        HeaderValue::from_static("Bearer A=B"),
    );
    assert!(bearer(&headers).is_none());
}

#[test]
fn operation_scopes_are_bounded_and_must_be_distinct_identifiers() {
    for name in ["", "one two", "verifier.read", &"x".repeat(129)] {
        assert!(gate().with_operation_scope(name).is_err());
    }
    let configured = gate().with_operation_scope("launch").expect("scope");
    assert!(configured.with_operation_scope("launch").is_err());
    let mut configured = gate();
    for index in 0..super::MAX_OPERATION_SCOPES {
        configured = configured
            .with_operation_scope(&index.to_string())
            .expect("scope");
    }
    assert!(configured.with_operation_scope("extra").is_err());
}

#[tokio::test]
async fn empty_router_serves_metadata_and_validates_http2_authority() {
    let router = Router::new()
        .route("/ready", get(|| async { StatusCode::OK }))
        .merge(
            gate()
                .with_operation_scope("vp.session.create")
                .expect("scope")
                .mount(Router::new()),
        );
    let request = Request::get(format!("https://api.example{METADATA}"))
        .version(Version::HTTP_2)
        .body(Body::empty())
        .expect("metadata request");
    let response = router.clone().oneshot(request).await.expect("metadata");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    let bytes = to_bytes(response.into_body(), 8192).await.expect("body");
    let metadata: ProtectedResourceMetadata = serde_json::from_slice(&bytes).expect("metadata");
    assert_eq!(metadata.resource, RESOURCE);
    assert_eq!(
        metadata.scopes_supported,
        ["verifier.read", "vp.session.create"]
    );
    assert_eq!(metadata.authorization_servers, [ISSUER]);

    let router = gate().mount(Router::new().route(MCP, post(|| async { StatusCode::OK })));
    let wrong_host = Request::get(RESOURCE)
        .header(header::HOST, "other.example")
        .body(Body::empty())
        .expect("host mismatch request");
    let response = router.clone().oneshot(wrong_host).await.expect("denial");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert!(!response.headers().contains_key(header::WWW_AUTHENTICATE));

    let missing_token = Request::post(MCP)
        .header(header::HOST, "API.EXAMPLE:443")
        .body(Body::empty())
        .expect("MCP request");
    let response = router.oneshot(missing_token).await.expect("denial");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert!(
        response.headers()[header::WWW_AUTHENTICATE]
            .to_str()
            .expect("challenge")
            .contains(METADATA)
    );
    let bytes = to_bytes(response.into_body(), 8192).await.expect("body");
    let error: HttpErrorEnvelope = serde_json::from_slice(&bytes).expect("error");
    assert_eq!(
        error
            .error
            .as_option()
            .expect("error detail")
            .code
            .as_known(),
        Some(HttpErrorCode::Unauthorized)
    );
}

#[test]
fn introspection_codec_bounds_and_escapes_credentials() {
    let request = |token: &str| super::TokenIntrospectionRequest {
        token: token.into(),
        token_type_hint: "access_token".into(),
        client_id: "client".into(),
        client_secret: "a+b &=".into(),
    };
    let form = super::introspection_form(request("a/b"))
        .ok()
        .expect("fixture");
    assert_eq!(
        form.as_str(),
        "token=a%2Fb&token_type_hint=access_token&client_id=client&client_secret=a%2Bb+%26%3D"
    );
    assert!(super::introspection_form(request(&"x".repeat(super::MAXIMUM_FORM_BYTES))).is_err());
    assert!(super::decode_introspection(b"{").is_err());
    assert!(
        super::decode_introspection(&vec![b' '; super::MAXIMUM_INTROSPECTION_BYTES + 1]).is_err()
    );
}
