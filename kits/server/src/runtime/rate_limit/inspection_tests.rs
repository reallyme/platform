// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Instant;

use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{HeaderMap, Request, StatusCode};
use axum::{Router, routing::post};
use secrecy::SecretString;
use tower::ServiceExt;

use super::{
    Listener, READ_PATH, RateLimitInspection, RateLimitInspectionErrorReason, ReadState,
    authorized, read_rate_limit,
};
use crate::http::{HttpListenerName, HttpRateLimitTierName};
use crate::runtime::{
    HttpRateLimitTierPolicy, RateLimitDecision, RateLimitReadErrorReason, RateLimitReader,
    RateLimitSourceIdentity,
};

const CREDENTIAL: &str = "a0f0a9a135c148a3bb7def462d782eab182ae6382bff8eb1ff9534f38993e319";

#[test]
fn inspection_requires_loopback_and_an_independent_credential() {
    assert!(
        RateLimitInspection::from_settings(None, None)
            .unwrap()
            .into_listener()
            .unwrap()
            .is_none()
    );
    for bind in [
        "0.0.0.0:8392",
        "192.0.2.5:8392",
        "127.0.0.1:0",
        "localhost:8392",
    ] {
        assert_eq!(
            RateLimitInspection::from_settings(Some(bind.into()), Some(CREDENTIAL.into()))
                .err()
                .map(|error| error.reason()),
            Some(RateLimitInspectionErrorReason::InvalidBindAddress)
        );
    }
    assert_eq!(
        RateLimitInspection::from_settings(Some("127.0.0.1:8392".into()), None)
            .err()
            .map(|error| error.reason()),
        Some(RateLimitInspectionErrorReason::IncompleteSettings)
    );
    for candidate in ["secret", "Bearer secret", ""] {
        assert_eq!(
            RateLimitInspection::from_settings(Some("[::1]:8392".into()), Some(candidate.into()))
                .err()
                .map(|error| error.reason()),
            Some(RateLimitInspectionErrorReason::InvalidCredential)
        );
    }
    assert!(
        RateLimitInspection::from_settings(Some("[::1]:8392".into()), Some(CREDENTIAL.into()))
            .unwrap()
            .into_listener()
            .unwrap()
            .is_some()
    );
}

#[test]
fn inspection_requires_one_exact_bearer_credential() {
    let mut headers = HeaderMap::new();
    let credential = SecretString::from(CREDENTIAL);
    assert!(!authorized(&headers, &credential));
    headers.insert(AUTHORIZATION, "Bearer invalid".parse().unwrap());
    assert!(!authorized(&headers, &credential));
    headers.insert(
        AUTHORIZATION,
        format!("bEaReR {CREDENTIAL}").parse().unwrap(),
    );
    assert!(authorized(&headers, &credential));
    headers.append(AUTHORIZATION, "Bearer invalid".parse().unwrap());
    assert!(!authorized(&headers, &credential));
}

#[test]
fn reader_reports_live_aggregate_counts_without_modifying_admission() {
    let reader = RateLimitReader::unbound();
    let tier = HttpRateLimitTierName::new("gateway").unwrap();
    assert_eq!(
        reader.read_tier(&tier).unwrap_err().reason(),
        RateLimitReadErrorReason::ListenerNotStarted
    );
    let policy = HttpRateLimitTierPolicy::new(1, 1, 1).unwrap();
    let registry = reader.bind(Arc::new(vec![(tier.clone(), policy)]));
    assert!(Arc::ptr_eq(&registry, &reader.bind(Arc::new(Vec::new()))));
    let unknown_tier = HttpRateLimitTierName::new("unknown").unwrap();
    assert!(reader.read_tier(&unknown_tier).unwrap().is_none());
    assert_eq!(
        reader.read_tier(&tier).unwrap().unwrap().retained_buckets(),
        0
    );

    let first = RateLimitSourceIdentity::PeerIp(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)));
    let second = RateLimitSourceIdentity::PeerIp(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 2)));
    let now = Instant::now();
    assert_eq!(
        registry.allow_at(&tier, first, now),
        RateLimitDecision::Allowed
    );
    assert_eq!(
        registry.allow_at(&tier, second, now),
        RateLimitDecision::Allowed
    );
    let snapshot = reader.read_tier(&tier).unwrap().unwrap();
    assert_eq!(snapshot.policy(), policy);
    assert_eq!(snapshot.effective_source_capacity(), 1);
    assert_eq!(snapshot.retained_buckets(), 1);
    assert_eq!(snapshot.overflow_buckets(), 1);
    assert_eq!(
        registry.allow_at(&tier, first, now),
        RateLimitDecision::SourceLimitReached
    );
}

#[tokio::test]
async fn inspection_preserves_json_fields_and_validates_the_generated_request() {
    let reader = RateLimitReader::unbound();
    let tier = HttpRateLimitTierName::new("public").unwrap();
    let policy = HttpRateLimitTierPolicy::new(2, 3, 4).unwrap();
    reader.bind(Arc::new(vec![(tier, policy)]));
    let router = Router::new()
        .route(READ_PATH, post(read_rate_limit))
        .with_state(Arc::new(ReadState {
            credential: SecretString::from(CREDENTIAL),
            listeners: vec![(
                Listener::Http(HttpListenerName::new("gateway").unwrap()),
                reader,
            )],
        }));
    let request = |body| {
        Request::post(READ_PATH)
            .header(CONTENT_TYPE, "application/json")
            .header(AUTHORIZATION, format!("Bearer {CREDENTIAL}"))
            .body(Body::from(body))
            .unwrap()
    };

    let response = router
        .clone()
        .oneshot(request(
            r#"{"transport":"http","listener":"gateway","tier":"public"}"#,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), 1024).await.unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        value,
        serde_json::json!({
            "refill_tokens_per_second": 2,
            "burst_tokens": 3,
            "configured_source_capacity": 4,
            "effective_source_capacity": 4,
            "ipv6_source_prefix_len": policy.ipv6_source_prefix_len(),
            "scope": "per_source",
            "retained_buckets": 0,
            "overflow_buckets": 0,
        })
    );

    for invalid in [
        r#"{"listener":"gateway","tier":"public"}"#,
        r#"{"transport":"http","listener":"gateway"}"#,
        r#"{"transport":"http","listener":"gateway","tier":"public","unknown":true}"#,
        r#"{"transport":"unknown","listener":"gateway","tier":"public"}"#,
    ] {
        let response = router.clone().oneshot(request(invalid)).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
