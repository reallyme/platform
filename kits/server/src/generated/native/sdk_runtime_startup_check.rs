// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_startup_check.proto. Do not edit.

/// Bounded deadline for one app startup check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartupCheckTimeout(Duration);

/// Typed startup-check deadline validation failure.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("invalid startup check timeout")]
pub struct StartupCheckTimeoutError {
    reason: StartupCheckTimeoutErrorReason,
}

/// Validation reason for an app startup-check deadline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupCheckTimeoutErrorReason {
    /// The deadline is zero.
    MustBeGreaterThanZero,
    /// The deadline exceeds the allowed operational bound.
    ExceedsMaximum,
}

const _: fn(StartupCheckTimeoutError) -> StartupCheckTimeoutErrorReason =
    StartupCheckTimeoutError::reason;

const _: fn(Duration) -> Result<StartupCheckTimeout, StartupCheckTimeoutError> =
    StartupCheckTimeout::new;

const _: fn(RuntimeStartupCheck, StartupCheckTimeout) -> RuntimeStartupCheck =
    RuntimeStartupCheck::with_timeout;
