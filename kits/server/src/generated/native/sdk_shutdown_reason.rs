// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_shutdown_reason.proto. Do not edit.

/// Identifies which operating system signal initiated termination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutdownReason {
    /// Shutdown was initiated by `CTRL+C`.
    CtrlC,
    /// Shutdown was initiated by `SIGTERM`.
    Sigterm,
    /// Shutdown was initiated because a background task owner was dropped.
    Drop,
    /// Shutdown was initiated, but the specific reason could not be determined.
    Unknown,
}
