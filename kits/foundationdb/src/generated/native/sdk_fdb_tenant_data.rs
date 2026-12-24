// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/foundationdb_sdk_fdb_tenant_data.proto. Do not edit.

/// Validated maximum response bytes for one range request.
#[derive(Clone, Copy)]
pub struct TenantDataRangeTargetBytes(NonZeroUsize);

/// A bounded number of key-value pairs to return from one range read.
#[derive(Clone, Copy)]
pub struct TenantDataRangeLimit(NonZeroUsize);

/// Validated cluster-side transaction byte ceiling.
#[derive(Clone, Copy)]
pub struct TenantTransactionSizeLimit(i32);

/// A borrowed application key validated against the kit's reserved namespace.
#[derive(Clone, Copy)]
pub struct TenantDataKey<'a> {
    bytes: &'a [u8],
}

/// A validated half-open range that cannot include metadata keys.
pub struct TenantDataRange<'a> {
    begin: TenantDataKey<'a>,
    end: TenantDataKey<'a>,
}

/// A finite reason for rejecting an application key or range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum TenantDataAccessErrorReason {
    /// Keys cannot be empty.
    #[error("tenant data key is empty")]
    EmptyKey,
    /// FoundationDB cannot accept a key above its size limit.
    #[error("tenant data key exceeds the size limit")]
    KeyTooLong,
    /// Kit metadata and FoundationDB system keys are outside application access.
    #[error("tenant data key is reserved")]
    ReservedKey,
    /// FoundationDB cannot accept a value above its size limit.
    #[error("tenant data value exceeds the size limit")]
    ValueTooLong,
    /// A range must have a non-empty, increasing interval.
    #[error("tenant data range bounds are invalid")]
    InvalidRange,
    /// A range could read or clear the kit's metadata keys.
    #[error("tenant data range overlaps reserved metadata")]
    ReservedRange,
    /// Range reads and transaction options must have bounded limits.
    #[error("tenant data limit is invalid")]
    InvalidRangeLimit,
    /// A mutation is prohibited by the transaction policy or key boundary.
    #[error("tenant data mutation is prohibited")]
    KeyChangingMutation,
}

const _: fn(i32) -> Result<TenantTransactionSizeLimit, TenantDataAccessErrorReason> =
    TenantTransactionSizeLimit::new;

const _: fn(usize) -> Result<TenantDataRangeTargetBytes, TenantDataAccessErrorReason> =
    TenantDataRangeTargetBytes::new;

const _: fn(usize) -> Result<TenantDataRangeLimit, TenantDataAccessErrorReason> =
    TenantDataRangeLimit::new;

const _: fn(TenantDataRangeLimit) -> usize = TenantDataRangeLimit::get;

impl<'a> TenantDataKey<'a> {
    /// Returns the validated tenant-relative bytes.
    pub fn as_bytes(self) -> &'a [u8] {
        self.bytes
    }
}

impl TenantDataRangeLimit {
    /// Largest page accepted by the tenant data capability.
    pub const MAX: usize = MAX_RANGE_RESULTS;
}
