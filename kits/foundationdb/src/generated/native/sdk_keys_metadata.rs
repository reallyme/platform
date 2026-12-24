// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/foundationdb_sdk_keys_metadata.proto. Do not edit.

/// Shared key prefix under `__meta`.
pub struct TenantMetadataVersionPrefix;

/// Tenant-scoped metadata key for schema-version.
pub struct TenantMetadataSchemaVersionKey {
    namespace: KeyNamespace,
    prefix: KeyPrefix,
}

/// Tenant-scoped metadata key for metadata creation timestamp.
pub struct TenantMetadataCreatedAtKey {
    namespace: KeyNamespace,
    prefix: KeyPrefix,
}

type TenantMetadataVersionPrefixComponentsSignature =
    fn() -> Result<(KeyNamespace, KeyPrefix), KeyLabelError>;
const _: TenantMetadataVersionPrefixComponentsSignature = TenantMetadataVersionPrefix::components;

const _: fn() -> Result<TenantMetadataSchemaVersionKey, KeyLabelError> =
    TenantMetadataSchemaVersionKey::new;

const _: fn() -> Result<TenantMetadataCreatedAtKey, KeyLabelError> =
    TenantMetadataCreatedAtKey::new;

/// Stable metadata namespace within each tenant.
pub const TENANT_METADATA_NAMESPACE: &str = "__meta";
