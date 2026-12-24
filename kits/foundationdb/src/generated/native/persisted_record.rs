// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/storage/v1/tenant.proto. Do not edit.

// Bind each discriminator to its message so unrelated records cannot share a tag.
pub(crate) trait PersistedMessage: Message {
    const TAG: u8;
    const MAX_BYTES: usize = MAX_PERSISTED_RECORD_BYTES;
}
impl PersistedMessage for SchemaVersion {
    const TAG: u8 = b'S';
}
impl PersistedMessage for CreationTime {
    const TAG: u8 = b'C';
}
#[cfg(feature = "tenant-admin")]
impl PersistedMessage for Reservation {
    const TAG: u8 = b'R';
}
#[cfg(feature = "tenant-admin")]
impl PersistedMessage for Completion {
    const TAG: u8 = b'T';
}
#[cfg(feature = "tenant-admin")]
impl PersistedMessage for ActiveOperation {
    const TAG: u8 = b'A';
}
#[cfg(feature = "tenant-admin")]
impl PersistedMessage for GenerationCutoff {
    const TAG: u8 = b'G';
}
#[cfg(feature = "tenant-admin")]
impl PersistedMessage for OperatorDeleteRecord {
    const TAG: u8 = b'I';
    const MAX_BYTES: usize = super::fdb::tenant::admin::delete_intent::MAX_DELETE_RECORD_BYTES;
}
