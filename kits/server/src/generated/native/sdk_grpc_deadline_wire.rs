// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_grpc_deadline_wire.proto. Do not edit.

/// Why a timeout configuration or metadata value was invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrpcDeadlineErrorReason {
    /// The timeout must be greater than zero.
    MustBeGreaterThanZero,
    /// The metadata field is empty.
    Empty,
    /// The metadata field is not valid visible ASCII.
    InvalidAscii,
    /// The metadata field did not contain a numeric value.
    MissingValue,
    /// The numeric portion could not be parsed.
    InvalidInteger,
    /// The metadata unit suffix is not supported by gRPC.
    InvalidUnit,
    /// The numeric portion exceeded the supported eight-digit format.
    TooManyDigits,
    /// The value overflowed the supported duration range.
    Overflow,
    /// More than one timeout was supplied for the call.
    DuplicateTimeout,
}
