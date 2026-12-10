// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![allow(clippy::expect_used, reason = "test setup and transport assertions")]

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
use reallyme_hsm_connect::{SigningGrant, register};
use reallyme_hsm_contract::generated::{
    connect::reallyme::platform::hsm::v1::SIGNING_SERVICE_SIGN_SPEC,
    proto::reallyme::platform::hsm::v1::{
        SignRequest, SignResponse, SigningAlgorithm, sign_request,
    },
};
use reallyme_hsm_kit::{Algorithm, Input, Key, MAX_MESSAGE_BYTES, Signature, Signer, Signing};
use tower::ServiceExt;

struct FixtureSigner(Key, AtomicUsize);

impl Signer for FixtureSigner {
    fn key(&self) -> &Key {
        &self.0
    }

    fn sign<'a>(&'a self, input: Input<'a>) -> Signing<'a> {
        Box::pin(async move {
            input.validate(self.0.algorithm())?;
            self.1.fetch_add(1, Ordering::Relaxed);
            let algorithm = self.0.algorithm();
            Signature::from_bytes(algorithm, &vec![9; algorithm.signature_bytes()])
        })
    }
}

fn request(wire: SignRequest, grant: Option<[u8; 32]>) -> Request<Body> {
    let mut request = Request::post(SIGNING_SERVICE_SIGN_SPEC.procedure)
        .header("content-type", "application/proto")
        .header("connect-protocol-version", "1")
        .body(Body::from(wire.try_encode_to_vec().expect("wire request")))
        .expect("request");
    if let Some(fingerprint) = grant {
        request
            .extensions_mut()
            .insert(SigningGrant::new(fingerprint));
    }
    request
}

fn sign_request(
    fingerprint: [u8; 32],
    algorithm: SigningAlgorithm,
    input: Option<sign_request::Input>,
) -> SignRequest {
    SignRequest {
        key_fingerprint: fingerprint.to_vec().into(),
        algorithm: algorithm.into(),
        input,
    }
}

#[tokio::test]
async fn connect_authorizes_the_key_and_validates_input_before_signing() {
    let signer = Arc::new(FixtureSigner(
        Key::new(Algorithm::Es256, b"fixture").expect("key"),
        AtomicUsize::new(0),
    ));
    let trusted = *signer.key().fingerprint();
    let router = register(connectrpc::Router::new(), signer.clone()).into_axum_router();
    let digest = |size| Some(sign_request::Input::Sha256Digest(vec![7; size].into()));
    let es256 = |input| sign_request(trusted, SigningAlgorithm::Es256, input);
    let valid = || request(es256(digest(32)), Some(trusted));
    let mut json = valid();
    json.headers_mut().insert(
        "content-type",
        axum::http::HeaderValue::from_static("application/json"),
    );
    let mut compressed = valid();
    compressed.headers_mut().insert(
        "content-encoding",
        axum::http::HeaderValue::from_static("gzip"),
    );
    for (call, expected) in [
        (json, StatusCode::UNSUPPORTED_MEDIA_TYPE),
        (compressed, StatusCode::NOT_IMPLEMENTED),
        (request(es256(digest(32)), None), StatusCode::UNAUTHORIZED),
        (
            request(es256(digest(32)), Some([0; 32])),
            StatusCode::FORBIDDEN,
        ),
        (
            request(
                sign_request([0; 32], SigningAlgorithm::Es256, digest(32)),
                Some(trusted),
            ),
            StatusCode::FORBIDDEN,
        ),
        (
            request(
                es256(Some(sign_request::Input::Message(vec![7; 32].into()))),
                Some(trusted),
            ),
            StatusCode::BAD_REQUEST,
        ),
        (request(es256(None), Some(trusted)), StatusCode::BAD_REQUEST),
        (
            request(es256(digest(31)), Some(trusted)),
            StatusCode::BAD_REQUEST,
        ),
        (
            request(
                sign_request(trusted, SigningAlgorithm::MlDsa65, digest(32)),
                Some(trusted),
            ),
            StatusCode::BAD_REQUEST,
        ),
    ] {
        let response = router
            .clone()
            .oneshot(call)
            .await
            .expect("Connect response");
        assert_eq!(response.status(), expected);
    }
    assert_eq!(signer.1.load(Ordering::Relaxed), 0);
    let response = router.oneshot(valid()).await.expect("Connect response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("response body")
        .to_bytes();
    let signature = SignResponse::decode_from_slice(&bytes).expect("decoded response");
    assert_eq!(signature.signature.as_slice(), [9; 64]);
    assert_eq!(signer.1.load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn connect_bounds_wire_and_signing_input_independently() {
    let algorithm = Algorithm::MlDsa65;
    let signer = Arc::new(FixtureSigner(
        Key::new(algorithm, b"fixture").expect("key"),
        AtomicUsize::new(0),
    ));
    let trusted = *signer.key().fingerprint();
    let router = register(connectrpc::Router::new(), signer.clone()).into_axum_router();
    let message = |size| {
        request(
            sign_request(
                trusted,
                SigningAlgorithm::MlDsa65,
                Some(sign_request::Input::Message(vec![7; size].into())),
            ),
            Some(trusted),
        )
    };
    let oversized_input = MAX_MESSAGE_BYTES.checked_add(1).expect("oversized input");
    for (length, status) in [
        (oversized_input, StatusCode::BAD_REQUEST),
        (524_288, StatusCode::TOO_MANY_REQUESTS),
    ] {
        let response = router.clone().oneshot(message(length)).await.expect("RPC");
        assert_eq!(response.status(), status);
    }
    assert_eq!(signer.1.load(Ordering::Relaxed), 0);

    let response = router
        .oneshot(message(MAX_MESSAGE_BYTES))
        .await
        .expect("RPC");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    let signature = SignResponse::decode_from_slice(&bytes).expect("signature response");
    assert_eq!(signature.signature.len(), algorithm.signature_bytes());
    assert_eq!(signer.1.load(Ordering::Relaxed), 1);
}
