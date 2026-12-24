// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectIdempotencyMetadataPolicy. Do not edit.

/// Idempotency metadata posture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectIdempotencyMetadataPolicy {
    /// Mutating RPCs may define reviewed idempotency metadata.
    #[default]
    ReviewedPerMethod,
}
