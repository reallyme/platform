// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/s3_sdk_object_key.proto. Do not edit.

/// Validated S3 object key.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct S3ObjectKey(String);

const _: fn(String) -> Result<S3ObjectKey, S3StorageError> = S3ObjectKey::new;

const _: fn(&S3ObjectKey) -> &str = S3ObjectKey::as_str;
