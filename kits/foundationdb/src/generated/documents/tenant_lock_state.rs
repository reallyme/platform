// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `TenantLockState`.
#[derive(serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum TenantLockState {
    /// unlocked.
    Unlocked,
    /// read only.
    ReadOnly,
    /// locked.
    Locked,
}
