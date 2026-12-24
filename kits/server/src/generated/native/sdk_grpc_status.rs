// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_grpc_status.proto. Do not edit.

/// Static gRPC status helper for transport-safe code and message pairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticGrpcStatus {
    code: GrpcStatusCode,
    message: &'static str,
}

/// Stable gRPC status codes emitted by infrastructure and service adapters.
///
/// These variants intentionally model transport semantics only. They are more
/// precise than a generic "conflict" bucket so callers can distinguish
/// `AlreadyExists`, `FailedPrecondition`, `Aborted`, and `DeadlineExceeded`
/// according to the actual failure mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrpcStatusCode {
    /// The caller supplied invalid input.
    InvalidArgument,
    /// The caller could not be authenticated.
    Unauthenticated,
    /// The caller is authenticated but not authorized.
    PermissionDenied,
    /// The requested resource does not exist.
    NotFound,
    /// The resource already exists.
    AlreadyExists,
    /// The system state does not satisfy a required precondition.
    FailedPrecondition,
    /// The operation was aborted due to concurrency or sequencing issues.
    Aborted,
    /// Capacity or quota has been exceeded.
    ResourceExhausted,
    /// The request exceeded its deadline.
    DeadlineExceeded,
    /// The downstream service is temporarily unavailable.
    Unavailable,
    /// An unexpected internal failure occurred.
    Internal,
}

/// Converts a type into a gRPC status.
///
/// Service-specific errors should implement this trait when they need full
/// control over both transport code and safe public error text. Implementations
/// must not leak internal diagnostics, secret material, downstream names, or
/// other non-public details through the returned status message.
pub trait ToGrpcStatus {
    /// Converts the value into a gRPC status.
    fn to_grpc_status(&self) -> Status;
}

const _: fn(GrpcStatusCode, &'static str) -> StaticGrpcStatus = StaticGrpcStatus::new;

const _: fn(&StaticGrpcStatus) -> GrpcStatusCode = StaticGrpcStatus::code;

const _: fn(&StaticGrpcStatus) -> &'static str = StaticGrpcStatus::message;
