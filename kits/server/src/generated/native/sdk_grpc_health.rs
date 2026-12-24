// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_grpc_health.proto. Do not edit.

pub use tonic_health::ServingStatus as GrpcHealthServingStatus;

pub use tonic_health::server::HealthReporter as GrpcHealthReporter;

pub use tonic_health::server::health_reporter;

const _: fn(HealthResponse) -> GrpcHealthServingStatus = self::grpc_health_serving_status;
