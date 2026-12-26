// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/foundationdb_sdk_fdb_tenant_delete_intent.proto. Do not edit.

/// Identity and progress persisted before starting tenant deletion.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DeleteRecord {
    /// The cluster that owns the original tenant ID.
    pub cluster: TenantAdminClusterId,
    /// The target tenant name.
    pub tenant: FoundationDbTenantName,
    /// The target tenant ID captured before deletion.
    pub original_id: i64,
    /// The latest durable state of the intent.
    pub state: DeleteRecordState,
    /// The control-tenant reservation when coordination is enabled.
    pub reservation: Option<DeleteReservation>,
}

/// The control-tenant reservation associated with a durable intent.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DeleteReservation {
    /// The control tenant that owns this reservation.
    pub control: ReservationControlTenant,
    /// The opaque operation identity.
    pub operation: ReservationId,
    /// The admission generation captured when the intent was created.
    pub generation: ReservationGeneration,
}

/// A durable intent could not be represented or validated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DeleteIntentError {
    /// The record is malformed or violates the operator recovery invariants.
    #[error("invalid durable delete intent")]
    InvalidRecord,
}

/// The operator's progress on a durable intent.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeleteRecordState {
    /// The outcome has yet to be reconciled.
    Pending,
    /// The recorded tenant ID no longer owns the name.
    OriginalAbsent,
    /// The recorded tenant exists with compatible metadata.
    MetadataSafe,
}

impl DeleteRecordState {
    /// The CLI output for this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::OriginalAbsent => "original-absent",
            Self::MetadataSafe => "metadata-safe",
        }
    }
}

const _: fn(&[u8]) -> Result<DeleteRecord, DeleteIntentError> = DeleteRecord::decode_protobuf;

type DeleteRecordEncodeProtobufSignature =
    fn(&DeleteRecord) -> Result<Zeroizing<Vec<u8>>, DeleteIntentError>;
const _: DeleteRecordEncodeProtobufSignature = DeleteRecord::encode_protobuf;

/// Maximum size of an intent file, including the format header.
pub const MAX_DELETE_RECORD_BYTES: usize = 320;
