// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_grpc_metadata.proto. Do not edit.

/// Stable correlation IDs attached to a gRPC request.
///
/// The server kit generates these IDs at ingress. Caller-supplied metadata is
/// never authoritative for server logs or downstream correlation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrpcCorrelationIds {
    request_id: RequestId,
    trace_id: TraceId,
}

const _: fn(RequestId, TraceId) -> GrpcCorrelationIds = GrpcCorrelationIds::new;

const _: fn(GrpcCorrelationIds) -> RequestId = GrpcCorrelationIds::request_id;

const _: fn(GrpcCorrelationIds) -> TraceId = GrpcCorrelationIds::trace_id;

const _: fn(&MetadataMap) -> Result<Option<RequestId>, GrpcMetadataError> =
    self::request_id_from_metadata;

const _: fn(&MetadataMap) -> Result<Option<TraceId>, GrpcMetadataError> =
    self::trace_id_from_metadata;

const _: fn(Status, GrpcCorrelationIds) -> Result<Status, GrpcMetadataError> =
    self::attach_correlation_ids_to_status;

/// Standard gRPC metadata key used for request identifiers.
pub const GRPC_REQUEST_ID_METADATA_KEY: &str = "x-request-id";

/// Standard gRPC metadata key used for trace identifiers.
pub const GRPC_TRACE_ID_METADATA_KEY: &str = "x-trace-id";
