// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_rate_limit_inspection.proto. Do not edit.

/// Typed and redacted failure to configure rate-limit inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("rate-limit inspection configuration failed: {reason:?}")]
pub struct RateLimitInspectionError {
    reason: RateLimitInspectionErrorReason,
}

/// Stable reason for rejecting the opt-in operator listener configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimitInspectionErrorReason {
    /// The bind address and credential must be configured together.
    IncompleteSettings,
    /// The named socket must use a literal loopback address and a nonzero port.
    InvalidBindAddress,
    /// The credential must be a 32-byte value encoded as lowercase hex.
    InvalidCredential,
    /// The built-in operator listener policy could not be constructed.
    ListenerConfiguration,
}

const _: fn(RateLimitInspectionError) -> RateLimitInspectionErrorReason =
    RateLimitInspectionError::reason;

type RateLimitInspectionFromSettingsSignature =
    fn(Option<OsString>, Option<OsString>) -> Result<RateLimitInspection, RateLimitInspectionError>;
const _: RateLimitInspectionFromSettingsSignature = RateLimitInspection::from_settings;

const _: fn(&mut RateLimitInspection, &mut HttpServerSpec) = RateLimitInspection::observe_http;

const _: fn(RateLimitInspection) -> Result<Option<HttpServerSpec>, RateLimitInspectionError> =
    RateLimitInspection::into_listener;

#[cfg(feature = "tonic-grpc")]
const _: fn(&mut RateLimitInspection, &mut GrpcServerSpec) = RateLimitInspection::observe_grpc;
