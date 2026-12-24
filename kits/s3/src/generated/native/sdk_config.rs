// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/s3_sdk_config.proto. Do not edit.

/// Typed S3-compatible object storage configuration.
pub struct S3StorageConfig {
    endpoint: Url,
    region: String,
    bucket: String,
    access_key_id: SecretString,
    secret_access_key: SecretString,
    session_token: Option<SecretString>,
    key_prefix: S3ObjectKey,
}

type S3StorageConfigNewSignature = fn(
    String,
    String,
    String,
    SecretString,
    SecretString,
    String,
) -> Result<S3StorageConfig, S3StorageError>;
const _: S3StorageConfigNewSignature = S3StorageConfig::new;

const _: fn(&S3StorageConfig) -> &str = S3StorageConfig::region;

const _: fn(&S3StorageConfig) -> &str = S3StorageConfig::bucket;

const _: fn(S3StorageConfig, SecretString) -> Result<S3StorageConfig, S3StorageError> =
    S3StorageConfig::with_session_token;

const _: fn(&S3StorageConfig) -> Option<&SecretString> = S3StorageConfig::session_token;

const _: fn(&S3StorageConfig, &str) -> Result<S3ObjectKey, S3StorageError> =
    S3StorageConfig::scoped_object_key;

impl S3StorageConfig {
    /// Returns the configured endpoint URL.
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    /// Returns the configured access key identifier.
    pub fn access_key_id(&self) -> &SecretString {
        &self.access_key_id
    }

    /// Returns the configured secret access key.
    pub fn secret_access_key(&self) -> &SecretString {
        &self.secret_access_key
    }

    /// Returns the configured default object key prefix.
    pub fn key_prefix(&self) -> &S3ObjectKey {
        &self.key_prefix
    }
}
