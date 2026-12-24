// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_transport_ids.proto. Do not edit.

/// Identifier parsing failures for request and trace IDs.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum IdentifierValueError {
    /// The value is not a valid UUID.
    #[error("identifier value is not a valid uuid")]
    InvalidUuid,
}

const _: fn() -> RequestId = RequestId::generate;

const _: fn(Uuid) -> RequestId = RequestId::from_uuid;

const _: fn(RequestId) -> Uuid = RequestId::into_uuid;

const _: fn(&str) -> Result<RequestId, IdentifierValueError> = RequestId::parse_str;

const _: fn() -> TraceId = TraceId::generate;

const _: fn(Uuid) -> TraceId = TraceId::from_uuid;

const _: fn(TraceId) -> Uuid = TraceId::into_uuid;

const _: fn(&str) -> Result<TraceId, IdentifierValueError> = TraceId::parse_str;
