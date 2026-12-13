// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use http::{Response, StatusCode, header};

use super::admit_response;
use crate::ErrorCode;

#[test]
fn accepts_only_explicit_success_framing() {
    for (content_type, streaming) in [
        ("application/proto", false),
        ("Application/Connect+Proto; example=value", true),
    ] {
        let response = Response::builder()
            .header(header::CONTENT_TYPE, content_type)
            .body(())
            .expect("response");
        assert!(admit_response(&response, streaming).is_ok());
        assert_eq!(
            admit_response(&response, !streaming)
                .expect_err("wrong framing")
                .code,
            ErrorCode::DataLoss
        );
    }

    let response = Response::new(());
    assert!(admit_response(&response, false).is_err());
    let duplicate = Response::builder()
        .header(header::CONTENT_TYPE, "application/proto")
        .header(header::CONTENT_TYPE, "application/proto")
        .body(())
        .expect("response");
    assert!(admit_response(&duplicate, false).is_err());
}

#[test]
fn accepts_standard_error_media_type_with_identity_encoding() {
    let error = Response::builder()
        .status(StatusCode::FORBIDDEN)
        .header(header::CONTENT_TYPE, "application/json")
        .body(())
        .expect("response");
    assert!(admit_response(&error, false).is_ok());
    for name in ["content-encoding", "connect-content-encoding"] {
        let response = Response::builder()
            .status(StatusCode::FORBIDDEN)
            .header(name, "gzip")
            .body(())
            .expect("response");
        assert!(admit_response(&response, true).is_err());
    }
}
