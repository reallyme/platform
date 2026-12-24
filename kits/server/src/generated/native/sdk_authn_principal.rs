// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_authn_principal.proto. Do not edit.

/// Strongly typed principal identifier.
///
/// Principal IDs are intentionally not raw `String` values in public APIs.
/// This keeps authentication/authorization boundaries explicit and avoids
/// accidental mixing with unrelated string identifiers.
#[derive(Clone, PartialEq, Eq, Hash, ZeroizeOnDrop)]
pub struct PrincipalId(String);

/// Authenticated principal resolved by a successful authenticator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedPrincipal {
    principal_id: PrincipalId,
    kind: PrincipalKind,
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

/// Explicit caller identity used at transport or service boundaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Principal {
    /// Explicit anonymous caller.
    Anonymous,
    /// Authenticated caller.
    Authenticated(AuthenticatedPrincipal),
}

const _: fn(&PrincipalId) -> &str = PrincipalId::as_str;

const _: fn(PrincipalId, PrincipalKind) -> AuthenticatedPrincipal = AuthenticatedPrincipal::new;

const _: fn(&AuthenticatedPrincipal) -> &PrincipalId = AuthenticatedPrincipal::principal_id;

const _: fn(&AuthenticatedPrincipal) -> PrincipalKind = AuthenticatedPrincipal::kind;

const _: fn(&Principal) -> bool = Principal::is_anonymous;

const _: fn(&Principal) -> bool = Principal::is_authenticated;

const _: fn(&Principal) -> Option<&AuthenticatedPrincipal> = Principal::authenticated;
