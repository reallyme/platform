// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

include!("../generated/native/sdk_authn_error.rs");

impl AuthnError {
    /// Creates an authentication infrastructure failure.
    pub const fn new(kind: AuthnErrorKind) -> Self {
        Self { kind }
    }

    /// Creates a principal-ID validation failure.
    pub const fn invalid_principal_id(reason: PrincipalIdValidationErrorReason) -> Self {
        Self {
            kind: AuthnErrorKind::InvalidPrincipalId(reason),
        }
    }

    /// Returns the low-cardinality failure kind.
    pub const fn kind(self) -> AuthnErrorKind {
        self.kind
    }
}
