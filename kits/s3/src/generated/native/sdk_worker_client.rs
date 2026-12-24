// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/s3_sdk_worker_client.proto. Do not edit.

/// S3-compatible client implemented with the Cloudflare Workers `fetch` runtime.
#[derive(Clone)]
pub struct WorkerS3StorageClient {
    config: Arc<S3StorageConfig>,
}

const _: fn(S3StorageConfig) -> WorkerS3StorageClient = WorkerS3StorageClient::new;

impl WorkerS3StorageClient {
    /// Loads one immutable object while enforcing a caller-selected response bound.
    pub async fn get_object(
        &self,
        relative_key: &str,
        maximum_bytes: usize,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, S3StorageError> {
        self.get_object_impl(relative_key, maximum_bytes).await
    }

    /// Deletes one immutable object idempotently after coordinator authorization.
    pub async fn delete_object(&self, relative_key: &str) -> Result<bool, S3StorageError> {
        self.delete_object_impl(relative_key).await
    }

    /// Inserts immutable ciphertext with a signed `If-None-Match: *` request.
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
