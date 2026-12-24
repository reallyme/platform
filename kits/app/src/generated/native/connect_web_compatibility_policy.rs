// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectWebCompatibilityPolicy. Do not edit.

/// Connect-Web compatibility posture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectWebCompatibilityPolicy {
    /// Connect-Web compatibility is allowed when it preserves the same protobuf contract.
    #[default]
    SameProtoContract,
}
