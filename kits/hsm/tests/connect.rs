// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![allow(clippy::expect_used, reason = "test setup and transport assertions")]
#![cfg(feature = "connect")]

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
use reallyme_hsm_contract::generated::{
    connect::reallyme::platform::hsm::v1::SIGNING_SERVICE_SIGN_SPEC,
    proto::reallyme::platform::hsm::v1::{
        SignRequest, SignResponse, SigningAlgorithm, sign_request,
    },
};
use reallyme_hsm_kit::connect::{SigningGrant, register};
use reallyme_hsm_kit::{Algorithm, Input, Key, Signature, Signer, Signing};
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
            Signature::from_bytes(self.0.algorithm(), &[9; 64])
        })
    }
}

fn request(fingerprint: [u8; 32], input: sign_request::Input, authorized: bool) -> Request<Body> {
    let wire = SignRequest {
        key_fingerprint: fingerprint.to_vec().into(),
        algorithm: SigningAlgorithm::Es256.into(),
        input: Some(input),
    };
    let mut request = Request::post(SIGNING_SERVICE_SIGN_SPEC.procedure)
        .header("content-type", "application/proto")
        .header("connect-protocol-version", "1")
        .body(Body::from(wire.try_encode_to_vec().expect("wire request")))
        .expect("request");
    if authorized {
        request
            .extensions_mut()
            .insert(SigningGrant::new(fingerprint));
    }
    request
}

#[tokio::test]
async fn connect_authorizes_the_key_and_validates_input_before_signing() {
    let signer = Arc::new(FixtureSigner(
        Key::new(Algorithm::Es256, b"fixture").expect("key"),
        AtomicUsize::new(0),
    ));
    let trusted = *signer.key().fingerprint();
    let router = register(connectrpc::Router::new(), signer.clone()).into_axum_router();
    let digest = || sign_request::Input::Sha256Digest(vec![7; 32].into());
    let mut json = request(trusted, digest(), true);
    json.headers_mut().insert(
        "content-type",
        axum::http::HeaderValue::from_static("application/json"),
    );
    let mut compressed = request(trusted, digest(), true);
    compressed.headers_mut().insert(
        "content-encoding",
        axum::http::HeaderValue::from_static("gzip"),
    );
    for (call, expected) in [
        (json, StatusCode::UNSUPPORTED_MEDIA_TYPE),
        (compressed, StatusCode::NOT_IMPLEMENTED),
        (request(trusted, digest(), false), StatusCode::UNAUTHORIZED),
        (request([0; 32], digest(), true), StatusCode::FORBIDDEN),
        (
            request(
                trusted,
                sign_request::Input::Message(vec![7; 32].into()),
                true,
            ),
            StatusCode::BAD_REQUEST,
        ),
        (
            request(
                trusted,
                sign_request::Input::Sha256Digest(vec![7; 31].into()),
                true,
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
    let response = router
        .oneshot(request(trusted, digest(), true))
        .await
        .expect("Connect response");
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
