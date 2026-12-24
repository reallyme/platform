// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `TenantMapEntry`.
#[derive(serde::Deserialize)]
struct TenantMapEntry {
    /// Document member `id`.
    id: i64,
    /// Document member `lock_state`.
    lock_state: TenantLockState,
}
impl TenantMapEntry {
    fn decode(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(bytes)
    }
}
