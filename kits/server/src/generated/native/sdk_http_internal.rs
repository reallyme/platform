// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_internal.proto. Do not edit.

/// Host-verified transport security posture attached to a request.
///
/// The host is responsible for setting this extension only after it has
/// independently verified the claimed transport property. App code must never
/// derive this from raw user-controlled headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifiedTransportSecurity {
    mutual_tls_verified: bool,
}

/// Correlation identifiers propagated on an internal service call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InternalCallCorrelationIds {
    request_id: RequestId,
    trace_id: TraceId,
}

/// Low-cardinality internal header propagation error.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum InternalRequestHeaderError {
    /// The internal caller identifier could not be represented safely.
    #[error("internal caller header is invalid")]
    InvalidCaller,
    /// The shared service token could not be represented safely.
    #[error("internal service token header is invalid")]
    InvalidServiceToken,
    /// Request or trace ID propagation failed.
    #[error("internal correlation header is invalid")]
    InvalidCorrelationId,
}

const _: fn() -> VerifiedTransportSecurity = VerifiedTransportSecurity::mutual_tls_verified;

const _: fn() -> VerifiedTransportSecurity = VerifiedTransportSecurity::not_verified;

const _: fn(VerifiedTransportSecurity) -> bool = VerifiedTransportSecurity::is_mutual_tls_verified;

const _: fn(InternalCallCorrelationIds) -> RequestId = InternalCallCorrelationIds::request_id;

const _: fn(InternalCallCorrelationIds) -> TraceId = InternalCallCorrelationIds::trace_id;

const _: fn(&Extensions) -> InternalCallCorrelationIds =
    self::internal_call_correlation_ids_from_extensions;

type AttachInternalRequestHeadersSignature =
    fn(
        &mut HeaderMap,
        &Extensions,
        &str,
        Option<&ServiceToken>,
    ) -> Result<InternalCallCorrelationIds, InternalRequestHeaderError>;
const _: AttachInternalRequestHeadersSignature = self::attach_internal_request_headers;

/// Standard header used to identify the internal service caller.
pub const X_INTERNAL_CALLER: HeaderName = HeaderName::from_static("x-internal-caller");

/// Standard header used to carry shared internal service tokens.
pub const X_SERVICE_TOKEN: HeaderName = HeaderName::from_static("x-service-token");
