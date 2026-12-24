// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/foundationdb_sdk_keys_prefix.proto. Do not edit.

/// A stable key prefix owned by a namespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyPrefix {
    value: &'static str,
}

const _: fn(&'static str) -> Result<KeyPrefix, KeyLabelError> = KeyPrefix::from_static;

const _: fn(KeyPrefix) -> &'static str = KeyPrefix::as_str;
