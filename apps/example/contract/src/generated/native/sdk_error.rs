// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/example_sdk_error.proto. Do not edit.

/// Low-cardinality example contract error kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExampleContractErrorKind {
    /// The hello operation is disabled by application policy.
    HelloDisabled,
    /// The application metric declarations are invalid.
    MetricConfigurationInvalid,
    /// The host-neutral port has not been configured.
    Unconfigured,
    /// The request is forbidden for policy or configuration reasons.
    PermissionDenied,
    /// The example app is unavailable.
    Unavailable,
    /// The requested operation exceeded its deadline.
    DeadlineExceeded,
}

/// Typed example contract error.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum ExampleContractError {
    /// The hello operation is disabled by application policy.
    #[error("example hello is disabled")]
    HelloDisabled,
    /// The application metric declarations are invalid.
    #[error("example metric configuration is invalid")]
    MetricConfigurationInvalid,
    /// The host-neutral port has not been configured.
    #[error("example contract port is unconfigured")]
    Unconfigured,
    /// The request is forbidden for policy or configuration reasons.
    #[error("example contract request forbidden")]
    PermissionDenied,
    /// The example app is unavailable.
    #[error("example contract target unavailable")]
    Unavailable,
    /// The requested operation exceeded its deadline.
    #[error("example contract deadline exceeded")]
    DeadlineExceeded,
}

const _: fn(ExampleContractError) -> FailureReason = ExampleContractError::reason;

const _: fn(ExampleContractError) -> ExampleContractErrorKind = ExampleContractError::kind;
