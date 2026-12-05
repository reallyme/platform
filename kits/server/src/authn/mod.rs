// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Authentication boundaries and principal types.

mod authenticator;
mod credentials;
mod decision;
mod error;
#[cfg(feature = "mcp-oauth")]
pub mod mcp_oauth;
mod principal;

pub use authenticator::Authentication;
pub use credentials::{ApiKey, BearerToken, Credentials, ServiceToken};
pub use decision::AuthenticationDecision;
pub use error::{AuthnError, AuthnErrorKind, PrincipalIdValidationErrorReason};
pub use principal::{AuthenticatedPrincipal, Principal, PrincipalId, PrincipalKind};
