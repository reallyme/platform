// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_ports_error.proto. Do not edit.

/// Generic host-neutral app port error.
///
/// Provider-specific failures belong to the app or adapter that owns the
/// provider. This boundary exposes only stable, low-cardinality classes.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AppPortError {
    /// The port was intentionally left unconfigured.
    #[error("app port is unconfigured")]
    Unconfigured,
    /// The port operation timed out before completion.
    #[error("app port operation timed out")]
    Timeout,
    /// The remote downstream port was unavailable.
    #[error("app downstream port unavailable")]
    Unavailable,
    /// The downstream response violated the expected contract.
    #[error("app port protocol violation")]
    ProtocolViolation,
    /// The requested downstream operation is not implemented.
    #[error("app port operation not implemented")]
    NotImplemented,
}

/// Backward-compatible alias for call sites that were binding a separate error-kind
/// type. Prefer [`AppPortError`] with [`AppPortError::as_metric_label()`].
pub type AppPortErrorKind = AppPortError;

const _: fn(AppPortError) -> &'static str = AppPortError::as_metric_label;
