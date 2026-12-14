// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{MAX_ACK, MAX_EVENT, WebhookEncoding, WebhookErrorReason, request, validate_response};
use bytes::Bytes;
use http_body_util::Full;
use hyper::Response;
use zeroize::Zeroizing;

#[test]
fn generated_method_is_origin_relative_and_fixed() {
    let build = |path, size| {
        request(
            "receiver.test",
            path,
            WebhookEncoding::Json,
            Zeroizing::new(vec![0; size]),
        )
    };
    let req = build("/test.v1.Callback/OnEvent", MAX_EVENT).unwrap();
    assert_eq!(req.headers()["host"], "receiver.test");
    assert_eq!(req.headers()["content-type"], "application/json");
    assert!(req.uri().authority().is_none());
    assert!(build("/a/b", MAX_EVENT + 1).is_err());
    for path in [
        "//host/send",
        "/a/b?query",
        "/a/../b",
        "/a/%2f",
        "/a/",
        "https://host/a/b",
    ] {
        assert!(matches!(build(path, 0), Err(WebhookErrorReason::Request)));
    }
}

#[tokio::test]
async fn only_bounded_matching_uncompressed_success_is_an_ack_candidate() {
    for encoding in [WebhookEncoding::Protobuf, WebhookEncoding::Json] {
        let build = |size| Full::new(Bytes::from(vec![1; size]));
        let response = || Response::builder().header("content-type", encoding.content_type());
        let valid = response().body(build(MAX_ACK)).unwrap();
        assert_eq!(
            validate_response(valid, encoding).await.unwrap().len(),
            MAX_ACK
        );
        for invalid in [
            response()
                .status(307)
                .header("location", "https://example.test")
                .body(build(1))
                .unwrap(),
            response().status(503).body(build(1)).unwrap(),
            response()
                .header("content-type", encoding.content_type())
                .body(build(1))
                .unwrap(),
            response()
                .header("content-encoding", "gzip")
                .body(build(1))
                .unwrap(),
            response().body(build(MAX_ACK + 1)).unwrap(),
            Response::new(build(1)),
        ] {
            assert_eq!(
                validate_response(invalid, encoding).await,
                Err(WebhookErrorReason::Response)
            );
        }
    }
}
