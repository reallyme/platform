// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectDeadlineMetadataPolicy. Do not edit.

/// Deadline/timeout metadata posture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectDeadlineMetadataPolicy {
    /// Caller deadlines are respected within host/server maximums.
    #[default]
    RespectCallerDeadlineWithinHostMaximum,
}
