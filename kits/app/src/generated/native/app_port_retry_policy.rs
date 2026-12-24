// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.AppPortRetryPolicy. Do not edit.

/// Host-neutral retry posture for app downstream ports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPortRetryPolicy {
    /// Do not retry the operation.
    NoRetry,
    /// Retry only when the operation is known to be idempotent.
    IdempotentOnly,
}
