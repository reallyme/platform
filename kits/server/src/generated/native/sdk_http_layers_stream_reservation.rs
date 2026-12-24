// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_layers_stream_reservation.proto. Do not edit.

/// Reasons a handler cannot proceed with a streamed response.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum HttpStreamAdmissionErrorReason {
    /// All listener stream slots are occupied.
    #[error("stream capacity exhausted")]
    Busy,
    /// The request has finished or was cancelled.
    #[error("stream admission closed")]
    Closed,
}

type HttpStreamAdmissionTryReserveSignature =
    fn(&HttpStreamAdmission) -> Result<(), HttpStreamAdmissionErrorReason>;
const _: HttpStreamAdmissionTryReserveSignature = HttpStreamAdmission::try_reserve;
