// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_grpc.proto. Do not edit.

const _: fn(TaskName, GrpcServerConfig) -> GrpcServerSpec = GrpcServerSpec::health_only;

const _: fn(TaskName, GrpcServerConfig, GrpcAppRoutes) -> GrpcServerSpec =
    GrpcServerSpec::with_routes;

const _: fn(GrpcServerSpec, Option<u32>) -> GrpcServerSpec =
    GrpcServerSpec::with_max_concurrent_streams;

const _: fn(GrpcServerSpec, bool, Option<GrpcTimeout>) -> GrpcServerSpec =
    GrpcServerSpec::with_deadline_policy;

const _: fn(GrpcServerSpec, u32) -> GrpcServerSpec =
    GrpcServerSpec::with_max_header_list_size_bytes;

const _: fn(GrpcServerSpec, Vec<GrpcMethodPolicy>) -> GrpcServerSpec =
    GrpcServerSpec::with_method_policies;

type GrpcServerSpecWithRateLimitPoliciesSignature = fn(
    GrpcServerSpec,
    std::sync::Arc<Vec<(HttpRateLimitTierName, HttpRateLimitTierPolicy)>>,
) -> GrpcServerSpec;
const _: GrpcServerSpecWithRateLimitPoliciesSignature = GrpcServerSpec::with_rate_limit_policies;

const _: fn(GrpcServerSpec, TrustedProxyHeaders) -> GrpcServerSpec =
    GrpcServerSpec::with_trusted_proxy_headers;

const _: fn(GrpcServerSpec, GrpcTransportTimeouts) -> GrpcServerSpec =
    GrpcServerSpec::with_transport_timeouts;

#[cfg(feature = "mtls")]
const _: fn(GrpcServerSpec, super::ListenerMutualTls) -> GrpcServerSpec =
    GrpcServerSpec::with_mutual_tls;
