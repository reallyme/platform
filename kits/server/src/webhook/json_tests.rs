// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{MAX_PATH_BYTES, acknowledge, parse_path};
use axum::http::{Response, StatusCode};
use bytes::Bytes;
use http_body_util::Full;

#[test]
fn paths_are_fixed_unambiguous_and_origin_relative() {
    for path in [
        "/",
        "/events/",
        "/inventory/v2/stock.changed",
        "/hooks/a-b_c~d",
    ] {
        assert_eq!(parse_path(path).unwrap().path(), path);
    }
    for path in [
        "",
        "hooks",
        "https://other.test/x",
        "//other",
        "/a/./b",
        "/a/../b",
        "/a//b",
        "/a%2fb",
        "/x?token",
        "/x#id",
        "/a\\b",
        "/a b",
    ] {
        assert!(parse_path(path).is_err());
    }
    assert!(parse_path(&format!("/{}", "x".repeat(MAX_PATH_BYTES))).is_err());
}

#[tokio::test]
async fn success_requires_a_bounded_complete_response() {
    for (status, size, success) in [
        (200, 4096, true),
        (202, 0, true),
        (204, 0, true),
        (200, 4097, false),
        (302, 0, false),
        (429, 0, false),
        (503, 0, false),
    ] {
        let response = Response::builder()
            .status(status)
            .body(Full::new(Bytes::from(vec![0; size])))
            .unwrap();
        let result = acknowledge(response).await;
        assert_eq!(result.is_ok(), success);
        if success {
            assert_eq!(result.unwrap(), StatusCode::from_u16(status).unwrap());
        }
    }
}
