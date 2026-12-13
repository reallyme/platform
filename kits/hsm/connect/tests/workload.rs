// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "native-server")]
#![allow(clippy::expect_used, reason = "fixture and request assertions")]

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use buffa::Message;
use http_body_util::BodyExt;
use reallyme_hsm_connect::{SigningGrant, workload_signing_router};
use reallyme_hsm_contract::generated::{
    connect::reallyme::platform::hsm::v1::SIGNING_SERVICE_SIGN_SPEC,
    proto::reallyme::platform::hsm::v1::{
        SignRequest, SignResponse, SigningAlgorithm, sign_request,
    },
};
use reallyme_hsm_kit::{Algorithm, ErrorReason, Input, Key, Signature, Signer, Signing};
use reallyme_server_kit::authn::{AuthenticatedPrincipal, Principal, PrincipalId, PrincipalKind};
use tower::ServiceExt;

const WORKLOAD: &str = "document-signer";
const OTHER_WORKLOAD: &str = "status-publisher";
const DIGEST: [u8; 32] = [7; 32];

struct FixtureSigner {
    key: Key,
    requests: AtomicUsize,
}

impl FixtureSigner {
    fn new() -> Self {
        Self {
            key: Key::new(Algorithm::Es256, b"test workload key").expect("key pin"),
            requests: AtomicUsize::new(0),
        }
    }
}

impl Signer for FixtureSigner {
    fn key(&self) -> &Key {
        &self.key
    }

    fn sign<'a>(&'a self, input: Input<'a>) -> Signing<'a> {
        Box::pin(async move {
            let Input::Sha256Digest(digest) = input else {
                return Err(ErrorReason::InvalidInput.into());
            };
            assert_eq!(digest, &DIGEST);
            self.requests.fetch_add(1, Ordering::Relaxed);
            Signature::from_bytes(Algorithm::Es256, &[9; 64])
        })
    }
}

fn principal_id(name: &str) -> PrincipalId {
    PrincipalId::new(name).expect("fixture principal")
}

fn principal(name: &str, kind: PrincipalKind) -> Principal {
    Principal::Authenticated(AuthenticatedPrincipal::new(principal_id(name), kind))
}

fn request(body: Body) -> Request<Body> {
    Request::post(SIGNING_SERVICE_SIGN_SPEC.procedure)
        .header("content-type", "application/proto")
        .header("connect-protocol-version", "1")
        .body(body)
        .expect("request")
}

fn signing_body(fingerprint: [u8; 32]) -> Body {
    let request = SignRequest {
        key_fingerprint: fingerprint.to_vec().into(),
        algorithm: SigningAlgorithm::Es256.into(),
        input: Some(sign_request::Input::Sha256Digest(DIGEST.to_vec().into())),
    };
    Body::from(request.try_encode_to_vec().expect("encode signing request"))
}

#[tokio::test]
async fn unverified_or_mismatched_workloads_are_denied_before_body_decode() {
    let signer = Arc::new(FixtureSigner::new());
    let fingerprint = *signer.key().fingerprint();
    let router = workload_signing_router(signer.clone(), principal_id(WORKLOAD));

    for (caller, expected) in [
        (None, StatusCode::UNAUTHORIZED),
        (Some(Principal::Anonymous), StatusCode::UNAUTHORIZED),
        (
            Some(principal(WORKLOAD, PrincipalKind::User)),
            StatusCode::FORBIDDEN,
        ),
        (
            Some(principal(OTHER_WORKLOAD, PrincipalKind::Service)),
            StatusCode::FORBIDDEN,
        ),
    ] {
        // The body would fail protobuf decoding if authentication did not
        // reject the request first. A header or stale grant cannot confer identity.
        let mut request = request(Body::from(vec![0xff]));
        request
            .headers_mut()
            .insert("x-workload-id", WORKLOAD.parse().expect("test header"));
        request
            .extensions_mut()
            .insert(SigningGrant::new(fingerprint));
        if let Some(caller) = caller {
            request.extensions_mut().insert(caller);
        }
        let response = router.clone().oneshot(request).await.expect("response");
        assert_eq!(response.status(), expected);
    }

    assert_eq!(signer.requests.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn verified_workload_signs_only_with_the_configured_key() {
    let signer = Arc::new(FixtureSigner::new());
    let fingerprint = *signer.key().fingerprint();
    let router = workload_signing_router(signer.clone(), principal_id(WORKLOAD));

    let mut wrong = request(signing_body([0; 32]));
    wrong
        .extensions_mut()
        .insert(principal(WORKLOAD, PrincipalKind::Service));
    let response = router.clone().oneshot(wrong).await.expect("response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(signer.requests.load(Ordering::Relaxed), 0);

    let mut permitted = request(signing_body(fingerprint));
    permitted
        .extensions_mut()
        .insert(principal(WORKLOAD, PrincipalKind::Service));
    permitted
        .extensions_mut()
        .insert(SigningGrant::new([0; 32]));
    let response = router.oneshot(permitted).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = response
        .into_body()
        .collect()
        .await
        .expect("response body")
        .to_bytes();
    let signature = SignResponse::decode_from_slice(&body).expect("decode signature");
    assert_eq!(signature.signature.as_slice(), [9; 64]);
    assert_eq!(signer.requests.load(Ordering::Relaxed), 1);
}
