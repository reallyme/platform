// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::principal::{AuthenticatedPrincipal, Principal};

include!("../generated/native/sdk_authn_decision.rs");

impl AuthenticationDecision {
    /// Converts a successful authentication outcome into a generic principal.
    pub fn into_principal(self) -> Option<Principal> {
        match self {
            Self::Authenticated(principal) => Some(Principal::Authenticated(principal)),
            Self::Anonymous => Some(Principal::Anonymous),
            Self::Rejected => None,
        }
    }
}
