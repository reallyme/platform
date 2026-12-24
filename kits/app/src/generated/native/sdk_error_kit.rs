// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_error_kit.proto. Do not edit.

/// App-kit validation error.
///
/// This error intentionally carries only low-cardinality enums. It never
/// includes raw app config, secrets, URLs, tokens, or arbitrary parser text.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("app-kit validation failed")]
pub struct AppKitError {
    field: AppKitField,
    reason: AppKitErrorReason,
}

/// Typed app-kit validation error reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppKitErrorReason {
    /// The value was empty.
    Empty,
    /// The value was too long.
    TooLong,
    /// The value had an invalid boundary.
    InvalidBoundary,
    /// The value contained invalid characters.
    InvalidCharacter,
}

const _: fn(AppKitField, AppKitErrorReason) -> AppKitError = AppKitError::new;

const _: fn(AppKitError) -> AppKitField = AppKitError::field;

const _: fn(AppKitError) -> AppKitErrorReason = AppKitError::reason;
