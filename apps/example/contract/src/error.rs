// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

use crate::generated::proto::reallyme::example::v1::FailureReason;

include!("generated/native/sdk_error.rs");

impl ExampleContractError {
    /// Returns the protobuf reason retained across host and transport mappings.
    pub const fn reason(self) -> FailureReason {
        match self {
            Self::HelloDisabled => FailureReason::HelloDisabled,
            Self::MetricConfigurationInvalid => FailureReason::MetricConfigurationInvalid,
            Self::Unconfigured => FailureReason::Unconfigured,
            Self::PermissionDenied => FailureReason::PermissionDenied,
            Self::Unavailable => FailureReason::Unavailable,
            Self::DeadlineExceeded => FailureReason::DeadlineExceeded,
        }
    }

    /// Returns the low-cardinality error kind.
    pub const fn kind(self) -> ExampleContractErrorKind {
        match self {
            Self::HelloDisabled => ExampleContractErrorKind::HelloDisabled,
            Self::MetricConfigurationInvalid => {
                ExampleContractErrorKind::MetricConfigurationInvalid
            }
            Self::Unconfigured => ExampleContractErrorKind::Unconfigured,
            Self::PermissionDenied => ExampleContractErrorKind::PermissionDenied,
            Self::Unavailable => ExampleContractErrorKind::Unavailable,
            Self::DeadlineExceeded => ExampleContractErrorKind::DeadlineExceeded,
        }
    }
}
