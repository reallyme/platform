// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_grpc_deadline.proto. Do not edit.

/// Validated gRPC timeout used for caller deadlines and server-side maximums.
///
/// This type intentionally rejects zero values so services fail closed rather
/// than accidentally running unbounded requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct GrpcTimeout(Duration);

const _: fn(Duration) -> Result<GrpcTimeout, GrpcDeadlineError> = GrpcTimeout::new;

const _: fn(GrpcTimeout) -> Duration = GrpcTimeout::as_duration;

/// Standard gRPC timeout metadata key.
pub const GRPC_TIMEOUT_METADATA_KEY: &str = "grpc-timeout";
