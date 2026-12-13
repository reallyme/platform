// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use zeroize::ZeroizeOnDrop;

use super::error::{AuthnError, PrincipalIdValidationErrorReason};

const MAXIMUM_PRINCIPAL_ID_LENGTH: usize = 128;

/// Strongly typed principal identifier.
///
/// Principal IDs are intentionally not raw `String` values in public APIs.
/// This keeps authentication/authorization boundaries explicit and avoids
/// accidental mixing with unrelated string identifiers.
#[derive(Clone, PartialEq, Eq, Hash, ZeroizeOnDrop)]
pub struct PrincipalId(String);

impl PrincipalId {
    /// Constructs a validated principal identifier.
    pub fn new(value: impl Into<String>) -> Result<Self, AuthnError> {
        // Own the value in wiping storage before validation so rejected identifiers are erased too.
        let id = Self(value.into());
        let value = id.as_str();

        if value.is_empty() {
            return Err(AuthnError::invalid_principal_id(
                PrincipalIdValidationErrorReason::Empty,
            ));
        }

        if value.len() > MAXIMUM_PRINCIPAL_ID_LENGTH {
            return Err(AuthnError::invalid_principal_id(
                PrincipalIdValidationErrorReason::TooLong,
            ));
        }

        if value.bytes().all(is_allowed_principal_id_byte) {
            return Ok(id);
        }

        Err(AuthnError::invalid_principal_id(
            PrincipalIdValidationErrorReason::InvalidCharacters,
        ))
    }

    /// Returns the validated identifier for authorization and lookup.
    /// Keep it out of logs and metric labels because it can identify a person.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for PrincipalId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PrincipalId([REDACTED])")
    }
}

/// Generic authenticated principal kinds supported by the infrastructure
/// layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrincipalKind {
    /// End-user principal.
    User,
    /// Service or workload principal.
    Service,
}

/// Authenticated principal resolved by a successful authenticator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedPrincipal {
    principal_id: PrincipalId,
    kind: PrincipalKind,
}

// The identifier wipes on field drop. The principal kind only records the caller category.
impl ZeroizeOnDrop for AuthenticatedPrincipal {}

impl AuthenticatedPrincipal {
    /// Creates an authenticated principal.
    pub const fn new(principal_id: PrincipalId, kind: PrincipalKind) -> Self {
        Self { principal_id, kind }
    }

    /// Returns the principal identifier.
    pub fn principal_id(&self) -> &PrincipalId {
        &self.principal_id
    }

    /// Returns the principal kind.
    pub const fn kind(&self) -> PrincipalKind {
        self.kind
    }
}

/// Explicit caller identity used at transport or service boundaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Principal {
    /// Explicit anonymous caller.
    Anonymous,
    /// Authenticated caller.
    Authenticated(AuthenticatedPrincipal),
}

impl ZeroizeOnDrop for Principal {}

impl Principal {
    /// Returns whether the principal is anonymous.
    pub const fn is_anonymous(&self) -> bool {
        matches!(self, Self::Anonymous)
    }

    /// Returns whether the principal is authenticated.
    pub const fn is_authenticated(&self) -> bool {
        matches!(self, Self::Authenticated(_))
    }

    /// Returns the authenticated principal, if present.
    pub const fn authenticated(&self) -> Option<&AuthenticatedPrincipal> {
        match self {
            Self::Anonymous => None,
            Self::Authenticated(principal) => Some(principal),
        }
    }
}

const fn is_allowed_principal_id_byte(value: u8) -> bool {
    value.is_ascii_alphanumeric()
        || value == b'-'
        || value == b'_'
        || value == b'.'
        || value == b':'
}

#[cfg(test)]
#[path = "principal_tests.rs"]
mod tests;
