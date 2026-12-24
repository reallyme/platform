// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

include!("../generated/native/sdk_authz_error.rs");

impl AuthzError {
    /// Creates an authorization infrastructure failure.
    pub const fn new(kind: AuthzErrorKind) -> Self {
        Self { kind }
    }

    /// Creates a permission-name validation failure.
    pub const fn invalid_permission(reason: PermissionValidationErrorReason) -> Self {
        Self {
            kind: AuthzErrorKind::InvalidPermission(reason),
        }
    }

    /// Returns the low-cardinality failure kind.
    pub const fn kind(self) -> AuthzErrorKind {
        self.kind
    }
}
