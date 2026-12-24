// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/s3_sdk_upload.proto. Do not edit.

const _: fn(S3ObjectKey, String, Vec<u8>) -> Result<S3PutObjectRequest, S3StorageError> =
    S3PutObjectRequest::new;

const _: fn(&S3PutObjectRequest) -> &str = S3PutObjectRequest::content_type;

const _: fn(&S3PutObjectRequest) -> &[u8] = S3PutObjectRequest::body;

impl S3PutObjectRequest {
    /// Returns the destination object key.
    pub fn object_key(&self) -> &S3ObjectKey {
        &self.object_key
    }
}

/// Maximum body accepted by a single buffered object upload.
pub const MAX_S3_UPLOAD_BYTES: usize = 67108864;
