// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_authz_error.proto. Do not edit.

/// Typed authorization infrastructure failures.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("authorization infrastructure failed")]
pub struct AuthzError {
    kind: AuthzErrorKind,
}

/// Why a permission name is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionValidationErrorReason {
    /// The value was empty.
    Empty,
    /// The value exceeded the supported maximum length.
    TooLong,
    /// The value contained unsupported characters.
    InvalidCharacters,
}

/// Authorization infrastructure failure kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthzErrorKind {
    /// The backend dependency required for authorization is unavailable.
    BackendUnavailable,
    /// The authorization runtime is misconfigured.
    InvalidConfiguration,
    /// The permission name is invalid.
    InvalidPermission(PermissionValidationErrorReason),
    /// Internal infrastructure failure.
    Internal,
}

const _: fn(AuthzErrorKind) -> AuthzError = AuthzError::new;

const _: fn(PermissionValidationErrorReason) -> AuthzError = AuthzError::invalid_permission;

const _: fn(AuthzError) -> AuthzErrorKind = AuthzError::kind;
