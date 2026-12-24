// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_authn_error.proto. Do not edit.

/// Typed authentication infrastructure failures.
///
/// These failures are distinct from ordinary credential rejection. Transport
/// layers should map them intentionally and should not leak internal
/// diagnostics or credential details publicly.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("authentication infrastructure failed")]
pub struct AuthnError {
    kind: AuthnErrorKind,
}

/// Why a principal identifier is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrincipalIdValidationErrorReason {
    /// The value was empty.
    Empty,
    /// The value exceeded the supported maximum length.
    TooLong,
    /// The value contained unsupported characters.
    InvalidCharacters,
}

/// Authentication infrastructure failure kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthnErrorKind {
    /// The backend dependency required for authentication is unavailable.
    BackendUnavailable,
    /// The authentication runtime is misconfigured.
    InvalidConfiguration,
    /// The principal identifier is invalid.
    InvalidPrincipalId(PrincipalIdValidationErrorReason),
    /// Internal infrastructure failure.
    Internal,
}

const _: fn(AuthnErrorKind) -> AuthnError = AuthnError::new;

const _: fn(PrincipalIdValidationErrorReason) -> AuthnError = AuthnError::invalid_principal_id;

const _: fn(AuthnError) -> AuthnErrorKind = AuthnError::kind;
