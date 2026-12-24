// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/foundationdb_sdk_keys_error.proto. Do not edit.

/// Stable key-label validation failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum KeyLabelError {
    /// Key labels must contain at least one byte.
    #[error("key label is empty")]
    Empty,
    /// Key labels exceeded the bounded length policy.
    #[error("key label is too long")]
    TooLong,
    /// Key labels contained a byte outside the allowlist.
    #[error("key label contains an invalid byte")]
    InvalidByte,
}
