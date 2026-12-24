// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_lifecycle_error.proto. Do not edit.

/// Typed app lifecycle failure.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("app lifecycle operation failed")]
pub struct AppLifecycleError {
    kind: AppLifecycleErrorKind,
}

/// Low-cardinality app lifecycle failure kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppLifecycleErrorKind {
    /// App configuration was invalid or incomplete.
    Configuration,
    /// A dependency required by the app was unavailable.
    DependencyUnavailable,
    /// Startup, cleanup, or task execution timed out.
    Timeout,
    /// The app does not implement the requested lifecycle operation.
    NotImplemented,
    /// The host requested cancellation or shutdown.
    Cancelled,
}

const _: fn(AppLifecycleErrorKind) -> AppLifecycleError = AppLifecycleError::new;

const _: fn(AppLifecycleError) -> AppLifecycleErrorKind = AppLifecycleError::kind;
