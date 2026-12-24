// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectAuthMetadataPolicy. Do not edit.

/// Authentication metadata posture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectAuthMetadataPolicy {
    /// Auth metadata is extracted by adapters and must never be logged.
    #[default]
    ExtractAndRedact,
}
