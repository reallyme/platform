// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_grpc_policy.proto. Do not edit.

/// Native gRPC policy bundle enforced before app handlers run.
#[derive(Clone)]
pub struct GrpcPolicy {
    listener_name: Arc<str>,
    max_timeout: Option<GrpcTimeout>,
    deadline_required: bool,
    method_policies: Arc<Vec<GrpcMethodPolicy>>,
    rate_limit_registry: Arc<RateLimitRegistry>,
    trusted_proxy_headers: TrustedProxyHeaders,
    admission: GrpcAdmission,
}
