// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/s3_sdk_presign.proto. Do not edit.

/// Sensitive bearer capability for one exact S3-compatible immutable-object GET.
pub struct S3PresignedGet {
    url: Zeroizing<String>,
}

const _: fn(&S3PresignedGet) -> &str = S3PresignedGet::expose_url;

impl S3PresignedGet {
    /// Transfers the URL into an owned zeroizing string.
    #[must_use]
    pub fn into_url(self) -> Zeroizing<String> {
        self.url
    }
}

type PresignGetObjectSignature = fn(
    &S3StorageConfig,
    &S3ObjectKey,
    u32,
    OffsetDateTime,
) -> Result<S3PresignedGet, S3StorageError>;
const _: PresignGetObjectSignature = self::presign_get_object;

/// Maximum expiry accepted by AWS Signature Version 4 presigned requests.
pub const MAX_S3_PRESIGN_TTL_SECONDS: u32 = 604800;
