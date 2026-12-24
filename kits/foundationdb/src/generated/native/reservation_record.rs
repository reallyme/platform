// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/storage/v1/tenant.proto. Do not edit.

#[derive(Clone, Copy)]
pub(super) struct StoredReservation {
    pub(super) original_id: i64,
    pub(super) generation: ReservationGeneration,
    pub(super) epoch: u64,
    pub(super) claimant: ReservationId,
    pub(super) expires_at: i64,
    pub(super) phase: Phase,
}

#[derive(Clone, Copy)]
pub(super) struct CompletionTombstone {
    pub(super) original_id: i64,
    pub(super) generation: ReservationGeneration,
    pub(super) outcome: TenantDeleteResolution,
}

pub(super) enum ReservationRecord {
    Full(StoredReservation),
    Tombstone(CompletionTombstone),
}
