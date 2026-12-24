// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.S3PutObjectRequest. Do not edit.

/// Validated native view of `S3PutObjectRequest`.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct S3PutObjectRequest {
    #[zeroize(skip)]
    object_key: S3ObjectKey,
    content_type: String,
    body: Vec<u8>,
}
