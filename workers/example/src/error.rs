// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use buffa::{Message as _, MessageName as _};
use example_app::app::ExampleAppErrorKind;
use reallyme_app_kit::adapters::http::worker::{Response, Result};
use reallyme_app_kit::http_contract::ErrorDetail;
pub(crate) use reallyme_app_kit::http_contract::{
    ConnectErrorCode as WorkerConnectErrorCode, HttpErrorCode as WorkerPublicErrorCode,
};
use reallyme_example_contract::generated::proto::reallyme::example::v1::Failure;
use thiserror::Error;

use crate::response::{
    connect_error_response, connect_error_response_with_detail, stable_error_response,
    stable_error_response_with_detail,
};

pub(crate) const INTERNAL_ERROR_MESSAGE: &str = "Internal server error";
pub(crate) const METHOD_NOT_ALLOWED_MESSAGE: &str = "Method not allowed";
pub(crate) const NOT_FOUND_MESSAGE: &str = "Not found";
pub(crate) const UNAVAILABLE_MESSAGE: &str = "Service unavailable";
pub(crate) const FORBIDDEN_MESSAGE: &str = "Forbidden";
pub(crate) const INVALID_REQUEST_MESSAGE: &str = "Invalid request";

#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExampleWorkerHostError {
    #[error("example worker app config is invalid")]
    InvalidConfiguration,
    #[error("example app call failed")]
    App { kind: ExampleAppErrorKind },
}

pub(crate) fn map_worker_error(error: ExampleWorkerHostError) -> Result<Response> {
    let (code, message, status) = classify_worker_error(error);
    match app_failure_detail(error) {
        Ok(detail) => stable_error_response_with_detail(code, message, status, detail),
        Err(_) => stable_error_response(
            WorkerPublicErrorCode::InternalServerError,
            INTERNAL_ERROR_MESSAGE,
            500,
        ),
    }
}

pub(crate) fn classify_worker_error(
    error: ExampleWorkerHostError,
) -> (WorkerPublicErrorCode, &'static str, u16) {
    match error {
        ExampleWorkerHostError::InvalidConfiguration => (
            WorkerPublicErrorCode::InternalServerError,
            INTERNAL_ERROR_MESSAGE,
            500,
        ),
        ExampleWorkerHostError::App {
            kind: ExampleAppErrorKind::HelloDisabled,
        } => (WorkerPublicErrorCode::Forbidden, FORBIDDEN_MESSAGE, 403),
        ExampleWorkerHostError::App {
            kind: ExampleAppErrorKind::MetricConfigurationInvalid,
        } => (
            WorkerPublicErrorCode::InternalServerError,
            INTERNAL_ERROR_MESSAGE,
            500,
        ),
        ExampleWorkerHostError::App {
            kind: ExampleAppErrorKind::DeadlineExceeded,
        } => (
            WorkerPublicErrorCode::ServiceUnavailable,
            UNAVAILABLE_MESSAGE,
            503,
        ),
    }
}

pub(crate) fn map_worker_connect_error(error: ExampleWorkerHostError) -> Result<Response> {
    let (code, message, status) = classify_worker_connect_error(error);
    match app_failure_detail(error) {
        Ok(detail) => connect_error_response_with_detail(code, message, status, detail),
        Err(_) => connect_error_response(
            WorkerConnectErrorCode::Internal,
            INTERNAL_ERROR_MESSAGE,
            500,
        ),
    }
}

pub(crate) fn classify_worker_connect_error(
    error: ExampleWorkerHostError,
) -> (WorkerConnectErrorCode, &'static str, u16) {
    match error {
        ExampleWorkerHostError::App {
            kind: ExampleAppErrorKind::HelloDisabled,
        } => (
            WorkerConnectErrorCode::PermissionDenied,
            FORBIDDEN_MESSAGE,
            403,
        ),
        ExampleWorkerHostError::App {
            kind: ExampleAppErrorKind::MetricConfigurationInvalid,
        }
        | ExampleWorkerHostError::InvalidConfiguration => (
            WorkerConnectErrorCode::Internal,
            INTERNAL_ERROR_MESSAGE,
            500,
        ),
        ExampleWorkerHostError::App {
            kind: ExampleAppErrorKind::DeadlineExceeded,
        } => (
            WorkerConnectErrorCode::DeadlineExceeded,
            UNAVAILABLE_MESSAGE,
            504,
        ),
    }
}

pub(crate) fn app_failure_detail(
    error: ExampleWorkerHostError,
) -> core::result::Result<Option<ErrorDetail>, ExampleWorkerHostError> {
    let ExampleWorkerHostError::App { kind } = error else {
        // Host configuration has no shared application failure reason.
        return Ok(None);
    };
    let value = Failure {
        reason: kind.reason().into(),
        ..Default::default()
    }
    .try_encode_to_vec()
    .map_err(|_| ExampleWorkerHostError::InvalidConfiguration)?;
    Ok(Some(ErrorDetail {
        r#type: Failure::FULL_NAME.to_owned(),
        value,
        ..Default::default()
    }))
}
