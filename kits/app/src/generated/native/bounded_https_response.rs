// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.BoundedHttpsResponse. Do not edit.

/// Validated native view of `BoundedHttpsResponse`.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct BoundedHttpsResponse {
    status_code: u16,
    content_type: Option<Vec<u8>>,
    captured_header: Option<Vec<u8>>,
    body: Vec<u8>,
}
