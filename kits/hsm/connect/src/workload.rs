// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use axum::{
    Router,
    extract::{Request, State},
    middleware::{self, Next},
    response::Response,
};
use connectrpc::{ConnectError, Router as ConnectRouter};
use reallyme_hsm_contract::generated::connect::reallyme::platform::hsm::v1::SIGNING_SERVICE_SIGN_SPEC;
use reallyme_hsm_kit::Signer;
use reallyme_server_kit::authn::{Principal, PrincipalId, PrincipalKind};

use crate::{SigningGrant, register};

struct SigningWorkload {
    principal: PrincipalId,
    fingerprint: [u8; 32],
}

#[derive(thiserror::Error, Debug)]
enum WorkloadAdmissionReason {
    #[error("authenticated signing workload required")]
    Unauthenticated,
    #[error("workload is outside the signing policy")]
    Denied,
}

impl SigningWorkload {
    fn grant(
        &self,
        principal: Option<&Principal>,
    ) -> Result<SigningGrant, WorkloadAdmissionReason> {
        let principal = principal
            .and_then(Principal::authenticated)
            .ok_or(WorkloadAdmissionReason::Unauthenticated)?;
        if principal.kind() != PrincipalKind::Service || principal.principal_id() != &self.principal
        {
            return Err(WorkloadAdmissionReason::Denied);
        }

        Ok(SigningGrant::new(self.fingerprint))
    }
}

/// Build a native signing route for one authenticated workload and one pinned key.
///
/// Mount behind the host's authentication layer, which must insert the
/// verified Server Kit [`Principal`] into the request extensions. The route
/// only derives signing grants from that principal and deployment policy.
/// Requests with a missing, anonymous, or mismatched principal are rejected
/// before the signing request body is read.
pub fn workload_signing_router(signer: Arc<dyn Signer>, principal: PrincipalId) -> Router {
    let policy = Arc::new(SigningWorkload {
        principal,
        fingerprint: *signer.key().fingerprint(),
    });
    let service = register(ConnectRouter::new(), signer).into_axum_service();
    Router::new()
        .route_service(SIGNING_SERVICE_SIGN_SPEC.procedure, service)
        .route_layer(middleware::from_fn_with_state(policy, authorize_signing))
}

async fn authorize_signing(
    State(policy): State<Arc<SigningWorkload>>,
    mut request: Request,
    next: Next,
) -> Result<Response, ConnectError> {
    let grant = policy
        .grant(request.extensions().get::<Principal>())
        .map_err(|reason| match reason {
            WorkloadAdmissionReason::Unauthenticated => {
                ConnectError::unauthenticated("authenticated signing workload required")
            }
            WorkloadAdmissionReason::Denied => {
                ConnectError::permission_denied("workload is outside the signing policy")
            }
        })?;
    // Other middleware may have attached a grant for another signing route.
    // Replace it with this route's grant derived from the verified principal.
    request.extensions_mut().insert(grant);
    Ok(next.run(request).await)
}
