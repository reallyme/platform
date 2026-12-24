// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/hsm_connect_sdk_workload.proto. Do not edit.

/// Build a native signing route for one authenticated workload and one pinned key.
///
/// Mount behind the host's authentication layer, which must insert the
/// verified Server Kit [`Principal`] into the request extensions. The route
/// only derives signing grants from that principal and deployment policy.
/// Requests with a missing, anonymous, or mismatched principal are rejected
/// before the signing request body is read.
pub fn workload_signing_router(signer: Arc<dyn Signer>, principal: PrincipalId) -> Router {
    workload_signing_router_impl(signer, principal)
}
