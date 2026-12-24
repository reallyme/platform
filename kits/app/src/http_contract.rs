// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The generated first-party HTTP wire types.

#[allow(missing_docs)]
#[path = "generated/mod.rs"]
mod generated;

pub use generated::reallyme::platform::http::v1::{
    ConnectErrorBody, ConnectErrorCode, ErrorDetail, HealthKind, HealthResponse, HealthStatus,
    HttpErrorBody, HttpErrorCode, HttpErrorEnvelope, LivenessState, RateLimitInspectionRequest,
    RateLimitInspectionResponse, RateLimitInspectionScope, RateLimitInspectionTransport,
    ReadinessState, VersionResponse, WorkerHealthResponse,
};
