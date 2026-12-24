// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/example_sdk_application_error.proto. Do not edit.

/// Low-cardinality example app error kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExampleAppErrorKind {
    /// The hello use-case is disabled by app config.
    HelloDisabled,
    /// Static app metric descriptors are invalid.
    MetricConfigurationInvalid,
    /// The caller's deadline elapsed before the use-case could run.
    DeadlineExceeded,
}

/// Host-neutral example app error.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum ExampleAppError {
    /// The hello use-case is disabled by app config.
    #[error("example app hello is disabled")]
    HelloDisabled,
    /// Static app metric descriptors are invalid.
    #[error("example app metric configuration is invalid")]
    MetricConfigurationInvalid,
    /// The caller's deadline elapsed before the use-case could run.
    #[error("example app deadline exceeded")]
    DeadlineExceeded,
}

const _: fn(ExampleAppError) -> ExampleAppErrorKind = ExampleAppError::kind;

const _: fn(ExampleAppError) -> Failure = ExampleAppError::failure;

const _: fn(ExampleAppError) -> Result<AppErrorContract, reallyme_app_kit::AppKitError> =
    ExampleAppError::contract;

const _: fn(ExampleAppErrorKind) -> FailureReason = ExampleAppErrorKind::reason;
