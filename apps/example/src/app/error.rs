// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use buffa::Enumeration as _;
use reallyme_app_kit::{
    AppErrorCategory, AppErrorCode, AppErrorContract, AppErrorRetryDisposition,
};
use reallyme_example_contract::generated::proto::reallyme::example::v1::{Failure, FailureReason};
use thiserror::Error;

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

impl ExampleAppError {
    /// Returns the low-cardinality error kind.
    pub const fn kind(self) -> ExampleAppErrorKind {
        match self {
            Self::HelloDisabled => ExampleAppErrorKind::HelloDisabled,
            Self::MetricConfigurationInvalid => ExampleAppErrorKind::MetricConfigurationInvalid,
            Self::DeadlineExceeded => ExampleAppErrorKind::DeadlineExceeded,
        }
    }

    /// Returns the protobuf failure shared by all application adapters.
    pub fn failure(self) -> Failure {
        Failure {
            reason: self.kind().reason().into(),
            ..Default::default()
        }
    }

    /// Returns the host-neutral public app error contract.
    pub fn contract(self) -> Result<AppErrorContract, reallyme_app_kit::AppKitError> {
        let code = AppErrorCode::new(self.kind().reason().proto_name())?;

        let category = match self {
            Self::HelloDisabled => AppErrorCategory::PermissionDenied,
            Self::MetricConfigurationInvalid => AppErrorCategory::Internal,
            Self::DeadlineExceeded => AppErrorCategory::DeadlineExceeded,
        };

        Ok(AppErrorContract::new(
            code,
            category,
            AppErrorRetryDisposition::NotRetryable,
        ))
    }
}

impl ExampleAppErrorKind {
    /// Returns the authoritative protobuf reason for this failure.
    pub const fn reason(self) -> FailureReason {
        match self {
            Self::HelloDisabled => FailureReason::HelloDisabled,
            Self::MetricConfigurationInvalid => FailureReason::MetricConfigurationInvalid,
            Self::DeadlineExceeded => FailureReason::DeadlineExceeded,
        }
    }
}
