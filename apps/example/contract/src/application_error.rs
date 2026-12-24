// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::generated::proto::reallyme::example::v1::{Failure, FailureReason};
use buffa::Enumeration as _;
use reallyme_app_kit::{
    AppErrorCategory, AppErrorCode, AppErrorContract, AppErrorRetryDisposition,
};
use thiserror::Error;

include!("generated/native/sdk_application_error.rs");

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
