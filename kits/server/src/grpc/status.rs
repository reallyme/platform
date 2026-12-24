// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use tonic::{Code, Status};

use super::error::{GrpcDeadlineError, GrpcMetadataError, GrpcReflectionError};

impl From<GrpcStatusCode> for Code {
    fn from(value: GrpcStatusCode) -> Self {
        match value {
            GrpcStatusCode::InvalidArgument => Code::InvalidArgument,
            GrpcStatusCode::Unauthenticated => Code::Unauthenticated,
            GrpcStatusCode::PermissionDenied => Code::PermissionDenied,
            GrpcStatusCode::NotFound => Code::NotFound,
            GrpcStatusCode::AlreadyExists => Code::AlreadyExists,
            GrpcStatusCode::FailedPrecondition => Code::FailedPrecondition,
            GrpcStatusCode::Aborted => Code::Aborted,
            GrpcStatusCode::ResourceExhausted => Code::ResourceExhausted,
            GrpcStatusCode::DeadlineExceeded => Code::DeadlineExceeded,
            GrpcStatusCode::Unavailable => Code::Unavailable,
            GrpcStatusCode::Internal => Code::Internal,
        }
    }
}

include!("../generated/native/sdk_grpc_status.rs");

impl StaticGrpcStatus {
    /// Creates a static gRPC status helper.
    pub fn new(code: GrpcStatusCode, message: &'static str) -> Self {
        Self { code, message }
    }

    /// Returns the configured status code.
    pub fn code(&self) -> GrpcStatusCode {
        self.code
    }

    /// Returns the configured public message.
    pub fn message(&self) -> &'static str {
        self.message
    }
}

impl ToGrpcStatus for StaticGrpcStatus {
    fn to_grpc_status(&self) -> Status {
        Status::new(self.code.into(), self.message)
    }
}

impl ToGrpcStatus for GrpcMetadataError {
    fn to_grpc_status(&self) -> Status {
        StaticGrpcStatus::new(GrpcStatusCode::InvalidArgument, "invalid grpc metadata")
            .to_grpc_status()
    }
}

impl ToGrpcStatus for GrpcDeadlineError {
    fn to_grpc_status(&self) -> Status {
        match self {
            GrpcDeadlineError::InvalidTimeoutConfiguration { .. } => StaticGrpcStatus::new(
                GrpcStatusCode::FailedPrecondition,
                "grpc timeout configuration is invalid",
            )
            .to_grpc_status(),
            GrpcDeadlineError::InvalidTimeoutMetadata { .. } => StaticGrpcStatus::new(
                GrpcStatusCode::InvalidArgument,
                "invalid grpc timeout metadata",
            )
            .to_grpc_status(),
            GrpcDeadlineError::DeadlineExceeded => {
                StaticGrpcStatus::new(GrpcStatusCode::DeadlineExceeded, "deadline exceeded")
                    .to_grpc_status()
            }
        }
    }
}

impl ToGrpcStatus for GrpcReflectionError {
    fn to_grpc_status(&self) -> Status {
        StaticGrpcStatus::new(
            GrpcStatusCode::FailedPrecondition,
            "grpc reflection is not enabled for this environment",
        )
        .to_grpc_status()
    }
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
