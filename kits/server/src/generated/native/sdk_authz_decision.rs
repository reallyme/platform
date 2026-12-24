// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_authz_decision.proto. Do not edit.

/// Typed result of enforcing a denied authorization decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("authorization denied")]
pub struct AuthorizationDenied {
    reason: AuthorizationDenyReason,
}

/// Generic authorization denial reasons.
///
/// This enum remains intentionally infrastructure-oriented. Product-specific
/// permissions, roles, and policy explanations belong in domain or service
/// crates, not in the shared server kit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorizationDenyReason {
    /// Anonymous callers are not permitted for this authorization boundary.
    AnonymousNotAllowed,
    /// The principal lacks the required permission or scope.
    InsufficientPermissions,
    /// A generic policy evaluation denied the action.
    PolicyDenied,
}

/// Authorization outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use = "authorization decisions must be enforced or explicitly discarded"]
pub enum AuthorizationDecision {
    /// The action is permitted.
    Allow,
    /// The action is denied for the provided reason.
    Deny(AuthorizationDenyReason),
}

const _: fn(AuthorizationDenied) -> AuthorizationDenyReason = AuthorizationDenied::reason;

type AuthorizationDecisionRequireAllowSignature =
    fn(AuthorizationDecision) -> Result<(), AuthorizationDenied>;
const _: AuthorizationDecisionRequireAllowSignature = AuthorizationDecision::require_allow;
