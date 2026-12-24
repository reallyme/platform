// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectRequestEnvelopePolicy. Do not edit.

/// Request/response envelope posture for Connect adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectRequestEnvelopePolicy {
    /// Requests and responses should map directly to protobuf messages.
    #[default]
    ProtoMessagesAreCanonical,
}
