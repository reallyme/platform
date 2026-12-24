// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_authn_decision.proto. Do not edit.

/// Result of an authentication attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "authentication decisions must be enforced or explicitly discarded"]
pub enum AuthenticationDecision {
    /// The credentials were accepted and an authenticated principal was
    /// produced.
    Authenticated(AuthenticatedPrincipal),
    /// The request resolved explicitly as anonymous.
    Anonymous,
    /// The credentials were rejected without an infrastructure failure.
    Rejected,
}

const _: fn(AuthenticationDecision) -> Option<Principal> = AuthenticationDecision::into_principal;
