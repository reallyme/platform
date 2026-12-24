// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_grpc_app_routes.proto. Do not edit.

/// Typed gRPC route composition failure.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("invalid gRPC app routes")]
pub struct GrpcAppRoutesError {
    reason: GrpcAppRoutesErrorReason,
}

/// Stable reasons a gRPC route set cannot be composed safely.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrpcAppRoutesErrorReason {
    /// A service name is not a canonical protobuf service identifier.
    InvalidServiceName,
    /// The service name is owned by the runtime health implementation.
    ReservedServiceName,
    /// A service name was registered twice.
    DuplicateServiceName,
    /// The route set exceeded its reviewed service count.
    TooManyServices,
}

/// Stream registration is independent of the published service error contract.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GrpcStreamMethodErrorReason {
    /// A declared stream must reference a unique method on a registered service.
    #[error("invalid or duplicate gRPC stream method")]
    InvalidStreamMethod,
    /// The listener has too many streaming methods.
    #[error("gRPC stream method limit reached")]
    TooManyStreamMethods,
}

const _: fn(GrpcAppRoutesError) -> GrpcAppRoutesErrorReason = GrpcAppRoutesError::reason;

const _: fn() -> GrpcAppRoutes = GrpcAppRoutes::empty;

const _: fn(GrpcAppRoutes, &'static str) -> Result<GrpcAppRoutes, GrpcStreamMethodErrorReason> =
    GrpcAppRoutes::with_streaming_method;
