// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#[cfg(feature = "http")]
use axum::http::StatusCode;
use reallyme_app_kit::http_contract as wire;

use super::liveness::LivenessState;
use super::readiness::ReadinessState;

include!("../generated/native/health_status.rs");

include!("../generated/native/health_check_kind.rs");

include!("../generated/native/health_response.rs");

include!("../generated/native/sdk_health_response.rs");

impl HealthResponse {
    /// Creates a stable liveness response.
    pub fn for_liveness(state: LivenessState) -> Self {
        Self {
            kind: HealthCheckKind::Liveness,
            status: HealthStatus::from(state),
            liveness: Some(state),
            readiness: None,
        }
    }

    /// Creates a stable readiness response.
    pub fn for_readiness(state: ReadinessState) -> Self {
        Self {
            kind: HealthCheckKind::Readiness,
            status: HealthStatus::from(state),
            liveness: None,
            readiness: Some(state),
        }
    }

    /// Returns the HTTP status code associated with this health response.
    #[cfg(feature = "http")]
    pub fn http_status_code(self) -> StatusCode {
        match self.status {
            HealthStatus::Serving => StatusCode::OK,
            HealthStatus::NotServing => StatusCode::SERVICE_UNAVAILABLE,
        }
    }

    /// Returns the generic gRPC health serving status associated with this
    /// response.
    pub fn grpc_serving_status(self) -> GrpcServingStatus {
        match self.status {
            HealthStatus::Serving => GrpcServingStatus::Serving,
            HealthStatus::NotServing => GrpcServingStatus::NotServing,
        }
    }
}

impl From<LivenessState> for HealthStatus {
    fn from(_value: LivenessState) -> Self {
        Self::Serving
    }
}

impl From<ReadinessState> for HealthStatus {
    fn from(value: ReadinessState) -> Self {
        match value {
            ReadinessState::Ready => Self::Serving,
            ReadinessState::NotReady => Self::NotServing,
        }
    }
}

include!("../generated/documents/grpc_serving_status.rs");

#[cfg(test)]
#[path = "response_tests.rs"]
mod tests;
