// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/foundationdb_sdk_keys_namespace.proto. Do not edit.

/// Stable namespace label for a family of keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyNamespace {
    value: &'static str,
}

const _: fn(&'static str) -> Result<KeyNamespace, KeyLabelError> = KeyNamespace::from_static;

const _: fn(KeyNamespace) -> &'static str = KeyNamespace::as_str;
