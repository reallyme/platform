// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.JsonErrorResponse. Do not edit.

/// Validated native view of `JsonErrorResponse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonErrorResponse {
    status: StatusCode,
    body: JsonErrorEnvelope,
}
