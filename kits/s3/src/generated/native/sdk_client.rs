// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/s3_sdk_client.proto. Do not edit.

/// Minimal S3-compatible object storage client.
#[derive(Clone)]
pub struct S3StorageClient {
    http_client: Client,
    config: Arc<S3StorageConfig>,
}

const _: fn(S3StorageConfig) -> Result<S3StorageClient, S3StorageError> = S3StorageClient::new;

const _: fn(S3StorageConfig, rustls::RootCertStore) -> Result<S3StorageClient, S3StorageError> =
    S3StorageClient::new_with_custom_tls_roots;

impl S3StorageClient {
    /// Uploads a bounded object to S3-compatible storage with SigV4 request signing.
    pub async fn put_object(&self, request: S3PutObjectRequest) -> Result<(), S3StorageError> {
        self.put_object_impl(request).await
    }

    /// Loads one immutable object while enforcing a caller-selected response bound.
    pub async fn get_object(
        &self,
        relative_key: &str,
        maximum_bytes: usize,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, S3StorageError> {
        self.get_object_impl(relative_key, maximum_bytes).await
    }

    /// Deletes one immutable object idempotently after coordinator authorization.
    ///
    /// This transport does not decide whether deletion is allowed. The owning
    /// application must issue and persist the garbage-collection claim first.
    pub async fn delete_object(&self, relative_key: &str) -> Result<bool, S3StorageError> {
        self.delete_object_impl(relative_key).await
    }

    /// Inserts one immutable object using a signed `If-None-Match: *` request.
    pub async fn put_object_if_absent(
        &self,
        relative_key: &str,
        content_type: &str,
        body: &[u8],
    ) -> Result<bool, S3StorageError> {
        self.put_object_if_absent_impl(relative_key, content_type, body)
            .await
    }
}
