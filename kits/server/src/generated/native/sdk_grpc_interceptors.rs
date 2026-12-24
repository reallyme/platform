// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_grpc_interceptors.proto. Do not edit.

/// Interceptor that normalizes request and trace identifiers on inbound calls.
#[derive(Debug, Default, Clone, Copy)]
pub struct GrpcCorrelationInterceptor;

/// Interceptor scaffolding for synchronous gRPC authentication.
#[derive(Clone)]
pub struct GrpcAuthenticationInterceptor<Policy> {
    policy: Policy,
}

impl<Policy> GrpcAuthenticationInterceptor<Policy> {
    /// Creates a gRPC authentication interceptor from a policy.
    pub fn new(policy: Policy) -> Self {
        Self { policy }
    }
}

/// Interceptor scaffolding for synchronous gRPC authorization.
#[derive(Clone)]
pub struct GrpcAuthorizationInterceptor<Policy> {
    policy: Policy,
}

impl<Policy> GrpcAuthorizationInterceptor<Policy> {
    /// Creates a gRPC authorization interceptor from a policy.
    pub fn new(policy: Policy) -> Self {
        Self { policy }
    }
}

/// Synchronous authentication policy for gRPC interceptors.
///
/// Tonic interceptors are synchronous, so this scaffolding is intentionally
/// limited to lightweight transport-bound checks such as API-key headers, mTLS
/// metadata, or other already-available request metadata. Heavier async
/// authentication flows should happen inside service entrypoints or dedicated
/// middleware layers built outside this crate.
///
/// The interceptor type is generic over the policy instead of storing a trait
/// object. This preserves each policy's typed error surface and avoids erasing
/// transport mapping behavior behind `Box<dyn Error>`.
pub trait GrpcAuthenticationPolicy: Send + Sync {
    /// Typed policy failure.
    type Error: StdError + ToGrpcStatus + Send + Sync + 'static;
    /// Authenticates the request metadata.
    fn authenticate(&self, metadata: &MetadataMap) -> Result<Principal, Self::Error>;
}

/// Synchronous authorization policy for gRPC interceptors.
///
/// Like authentication, this remains synchronous because tonic interceptors do
/// not support async execution. It is meant for coarse transport-scoped checks,
/// not business authorization.
///
/// The interceptor type is generic over the policy instead of storing a trait
/// object. Service-specific authorization should keep product permission logic
/// outside server-kit and expose one typed, transport-safe error mapping.
pub trait GrpcAuthorizationPolicy: Send + Sync {
    /// Typed policy failure.
    type Error: StdError + ToGrpcStatus + Send + Sync + 'static;
    /// Authorizes the request metadata.
    fn authorize(&self, principal: &Principal, metadata: &MetadataMap) -> Result<(), Self::Error>;
}
