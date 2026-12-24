// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/s3_sdk_signing.proto. Do not edit.

const _: fn(S3SignedMethod) -> bool = S3SignedMethod::requires_if_none_match;

impl S3SignedRequest<'_> {
    /// Returns the exact allowlisted object URL covered by the signature.
    #[must_use]
    pub const fn object_url(&self) -> &Url {
        &self.object_url
    }

    /// Returns the SigV4 Authorization header value.
    #[must_use]
    pub fn authorization(&self) -> &str {
        self.authorization_impl()
    }

    /// Returns the `x-amz-date` header value.
    #[must_use]
    pub fn amz_date(&self) -> &str {
        self.amz_date_impl()
    }

    /// Returns the `x-amz-content-sha256` header value.
    #[must_use]
    pub fn payload_hash(&self) -> &str {
        self.payload_hash_impl()
    }

    /// Returns the signed operation.
    #[must_use]
    pub const fn method(&self) -> S3SignedMethod {
        self.method
    }

    /// Returns the signed temporary credential token, if configured.
    pub fn session_token(&self) -> Option<&str> {
        self.session_token_impl()
    }
}

/// Signs one bounded immutable-object operation using AWS Signature Version 4.
pub fn sign_object_request<'a>(
    config: &'a S3StorageConfig,
    method: S3SignedMethod,
    object_key: &S3ObjectKey,
    body: &[u8],
    timestamp: OffsetDateTime,
) -> Result<S3SignedRequest<'a>, S3StorageError> {
    sign_object_request_impl(config, method, object_key, body, timestamp)
}

/// SHA-256 digest of an empty request body, required by SigV4 GET requests.
pub const EMPTY_SHA256_HEX: &str =
    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
