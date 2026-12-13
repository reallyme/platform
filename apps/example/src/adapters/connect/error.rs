// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use buffa::MessageName as _;
use connectrpc::{ConnectError, ErrorCode, ErrorDetail};
use reallyme_app_kit::AppErrorCategory;

const FORBIDDEN_MESSAGE: &str = "Hello is disabled";
const REQUEST_FAILED_MESSAGE: &str = "Request could not be completed";
const INTERNAL_MESSAGE: &str = "Internal server error";

pub(super) fn map_example_app_error_to_connect_error(
    error: crate::app::ExampleAppError,
) -> ConnectError {
    let failure = error.failure();
    let Ok(contract) = error.contract() else {
        return ConnectError::new(ErrorCode::Internal, INTERNAL_MESSAGE);
    };
    let (code, message) = match contract.category() {
        AppErrorCategory::InvalidRequest => (ErrorCode::InvalidArgument, REQUEST_FAILED_MESSAGE),
        AppErrorCategory::Unauthenticated => (ErrorCode::Unauthenticated, REQUEST_FAILED_MESSAGE),
        AppErrorCategory::PermissionDenied => (ErrorCode::PermissionDenied, FORBIDDEN_MESSAGE),
        AppErrorCategory::NotFound => (ErrorCode::NotFound, REQUEST_FAILED_MESSAGE),
        AppErrorCategory::Conflict => (ErrorCode::AlreadyExists, REQUEST_FAILED_MESSAGE),
        AppErrorCategory::ResourceExhausted => {
            (ErrorCode::ResourceExhausted, REQUEST_FAILED_MESSAGE)
        }
        AppErrorCategory::Unavailable => (ErrorCode::Unavailable, REQUEST_FAILED_MESSAGE),
        AppErrorCategory::DeadlineExceeded => (ErrorCode::DeadlineExceeded, REQUEST_FAILED_MESSAGE),
        AppErrorCategory::Internal => (ErrorCode::Internal, INTERNAL_MESSAGE),
    };
    // Failure contains one finite enum field, so its encoded size is bounded.
    ConnectError::new(code, message).with_detail(ErrorDetail::from_message(
        reallyme_example_contract::generated::proto::reallyme::example::v1::Failure::FULL_NAME,
        &failure,
    ))
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
