// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_grpc_method_policy.proto. Do not edit.

/// Native gRPC method-level runtime policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrpcMethodPolicy {
    method: String,
    streaming: bool,
    rate_limit_tier: Option<HttpRateLimitTierName>,
    max_request_message_bytes: Option<usize>,
}

const _: fn(String, Option<HttpRateLimitTierName>, Option<usize>) -> GrpcMethodPolicy =
    GrpcMethodPolicy::new;

const _: fn(GrpcMethodPolicy) -> GrpcMethodPolicy = GrpcMethodPolicy::with_streaming;

const _: fn(&GrpcMethodPolicy) -> bool = GrpcMethodPolicy::is_streaming;

const _: fn(&GrpcMethodPolicy) -> &str = GrpcMethodPolicy::method;

const _: fn(&GrpcMethodPolicy) -> Option<&HttpRateLimitTierName> =
    GrpcMethodPolicy::rate_limit_tier;

const _: fn(&GrpcMethodPolicy) -> Option<usize> = GrpcMethodPolicy::max_request_message_bytes;
