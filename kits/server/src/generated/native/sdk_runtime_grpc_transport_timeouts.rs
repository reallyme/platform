// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_grpc_transport_timeouts.proto. Do not edit.

/// Invalid native gRPC transport deadline configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("invalid gRPC transport deadline: {reason:?}")]
pub struct GrpcTransportTimeoutsError {
    reason: GrpcTransportTimeoutsErrorReason,
}

/// Transport deadlines applied to every connection on one gRPC listener.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrpcTransportTimeouts {
    keepalive_interval: Duration,
    keepalive_timeout: Duration,
    max_age: Duration,
    drain_grace: Duration,
    idle_timeout: Duration,
    first_request_timeout: Duration,
}

/// Finite reason a native gRPC transport deadline is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrpcTransportTimeoutsErrorReason {
    /// A deadline must be positive to preserve a finite resource bound.
    Zero,
    /// The age and grace cannot be represented as one hard deadline.
    AgeOverflow,
    /// A deadline cannot be scheduled by the runtime clock.
    DeadlineOverflow,
}

const _: fn(GrpcTransportTimeoutsError) -> GrpcTransportTimeoutsErrorReason =
    GrpcTransportTimeoutsError::reason;

type GrpcTransportTimeoutsNewSignature =
    fn(
        Duration,
        Duration,
        Duration,
        Duration,
        Duration,
        Duration,
    ) -> Result<GrpcTransportTimeouts, GrpcTransportTimeoutsError>;
const _: GrpcTransportTimeoutsNewSignature = GrpcTransportTimeouts::new;
