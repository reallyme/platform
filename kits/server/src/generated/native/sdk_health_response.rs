// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_health_response.proto. Do not edit.

const _: fn(LivenessState) -> HealthResponse = HealthResponse::for_liveness;

const _: fn(ReadinessState) -> HealthResponse = HealthResponse::for_readiness;

const _: fn(HealthResponse) -> GrpcServingStatus = HealthResponse::grpc_serving_status;

#[cfg(feature = "http")]
const _: fn(HealthResponse) -> StatusCode = HealthResponse::http_status_code;
