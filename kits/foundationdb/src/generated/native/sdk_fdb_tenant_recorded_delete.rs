// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/foundationdb_sdk_fdb_tenant_recorded_delete.proto. Do not edit.

/// The FoundationDB cluster UID used to scope a durable delete record.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TenantAdminClusterId([u8; 32]);

/// The outcome of reconciling a durable intent against its original tenant ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TenantDeleteResolution {
    /// The recorded ID is absent from the tenant name's current mapping.
    OriginalAbsent,
    /// A transaction confirmed or repaired the original tenant's metadata.
    MetadataSafe,
}

const _: fn(&[u8]) -> Option<TenantAdminClusterId> = TenantAdminClusterId::from_bytes;

const _: fn(&TenantAdminClusterId) -> &[u8; 32] = TenantAdminClusterId::as_bytes;
