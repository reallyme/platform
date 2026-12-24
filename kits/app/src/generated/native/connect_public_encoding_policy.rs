// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectPublicEncodingPolicy. Do not edit.

/// Public RPC encoding posture for Connect-enabled apps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectPublicEncodingPolicy {
    /// Public RPC clients should prefer binary protobuf over JSON encodings.
    #[default]
    BinaryProtobufFirst,
}
