// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.S3SignedRequest. Do not edit.

/// Validated native view of `S3SignedRequest`.
pub struct S3SignedRequest<'a> {
    object_url: Url,
    authorization: Zeroizing<String>,
    amz_date: String,
    payload_hash: String,
    method: S3SignedMethod,
    session_token: Option<&'a secrecy::SecretString>,
}
