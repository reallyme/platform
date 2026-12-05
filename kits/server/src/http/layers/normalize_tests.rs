// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use axum::http::StatusCode;
use axum::response::IntoResponse;

use super::public_error_for_transport_response;

#[test]
fn protobuf_protocol_failures_are_never_replaced_by_json() {
    for media in [
        "application/x-protobuf",
        "Application/Proto; charset=binary",
        "application/connect+proto",
    ] {
        for status in [
            StatusCode::BAD_REQUEST,
            StatusCode::UNAUTHORIZED,
            StatusCode::CONFLICT,
            StatusCode::INTERNAL_SERVER_ERROR,
        ] {
            let response = (status, [("content-type", media)], vec![8, 1]).into_response();
            assert!(public_error_for_transport_response(&response).is_none());
        }
    }
}

#[test]
fn framework_text_errors_keep_the_existing_default_json_mapping() {
    let response = (StatusCode::BAD_REQUEST, "framework failure").into_response();
    assert!(public_error_for_transport_response(&response).is_some());
    let response = (
        StatusCode::BAD_REQUEST,
        [("content-type", "application/json")],
        "{}",
    )
        .into_response();
    assert!(public_error_for_transport_response(&response).is_none());
}
