// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

include!("../generated/native/sdk_authz_decision.rs");

impl AuthorizationDenied {
    /// Returns the safe, low-cardinality denial reason.
    pub const fn reason(self) -> AuthorizationDenyReason {
        self.reason
    }
}

impl AuthorizationDecision {
    /// Enforces the decision at an authorization boundary.
    pub const fn require_allow(self) -> Result<(), AuthorizationDenied> {
        match self {
            Self::Allow => Ok(()),
            Self::Deny(reason) => Err(AuthorizationDenied { reason }),
        }
    }
}

#[cfg(test)]
#[path = "decision_tests.rs"]
mod tests;
