// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_grpc_conventions.proto. Do not edit.

/// Host-neutral policy surface for app-owned gRPC adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrpcAdapterConventions;

impl GrpcAdapterConventions {
    /// App adapters should not start listeners.
    pub const APP_STARTS_LISTENER: bool = false;

    /// App adapters should not own reflection policy.
    pub const APP_OWNS_REFLECTION_POLICY: bool = false;

    /// App adapters should not expose internal errors.
    pub const APP_EXPOSES_INTERNAL_ERRORS: bool = false;
}
