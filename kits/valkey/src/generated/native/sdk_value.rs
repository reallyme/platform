// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/valkey_sdk_value.proto. Do not edit.

/// Validated binary key suffix.
#[derive(Clone, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub struct ValkeyKey(Vec<u8>);

/// Validated binary value that clears its allocation on drop.
#[derive(Clone, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub struct ValkeyValue(Vec<u8>);

/// Positive, bounded key expiration interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValkeyTimeToLive {
    milliseconds: u64,
}

const _: fn(Vec<u8>) -> ValkeyResult<ValkeyKey> = ValkeyKey::new;

const _: fn(&ValkeyKey) -> &[u8] = ValkeyKey::as_bytes;

const _: fn(Vec<u8>) -> ValkeyResult<ValkeyValue> = ValkeyValue::new;

const _: fn(&ValkeyValue) -> &[u8] = ValkeyValue::as_bytes;

const _: fn(Duration) -> ValkeyResult<ValkeyTimeToLive> = ValkeyTimeToLive::new;

impl ValkeyTimeToLive {
    /// Returns the TTL in whole milliseconds.
    pub const fn milliseconds(self) -> u64 {
        self.milliseconds
    }
}
