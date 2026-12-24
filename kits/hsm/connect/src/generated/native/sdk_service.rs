// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/hsm_connect_sdk_service.proto. Do not edit.

/// A host-authenticated workload's key grant.
///
/// The transport middleware inserts this value after verifying workload
/// credentials and resolving the authorized key from deployment policy.
#[derive(Clone)]
pub struct SigningGrant([u8; 32]);

const _: fn([u8; 32]) -> SigningGrant = SigningGrant::new;

/// Mount a signing capability. Requests without the authenticated host grant fail closed.
/// The signing procedure has an explicit transport limit. Hosts requiring a smaller limit
/// can set it on this procedure after registration.
pub fn register(router: Router, signer: Arc<dyn Signer>) -> Router {
    register_impl(router, signer)
}
