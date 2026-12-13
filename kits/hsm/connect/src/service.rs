// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use buffa::MessageName;
use connectrpc::guarded::ServiceRequest;
use connectrpc::{
    ConnectError, ErrorDetail, Limits, RequestContext, Response, Router, ServiceResult,
};
use reallyme_hsm_contract::generated::{
    connect::reallyme::platform::hsm::v1::{
        SIGNING_SERVICE_SIGN_SPEC, SigningService, SigningServiceExt,
    },
    proto::reallyme::platform::hsm::v1::{
        __buffa::view::{SignRequestView, oneof::sign_request::Input as WireInput},
        SignResponse, SigningAlgorithm, SigningFailure, SigningFailureReason,
    },
};

use reallyme_hsm_kit::{Algorithm, Error as SigningError, ErrorReason, Input, Signer};

// Leave room for protobuf fields and framing above the 500,000-byte signing input
// limit while bounding how much the transport can buffer before input validation.
const MAX_SIGN_REQUEST_BYTES: usize = 524_288;

/// A host-authenticated workload's key grant.
///
/// The transport middleware inserts this value after verifying workload
/// credentials and resolving the authorized key from deployment policy.
#[derive(Clone)]
pub struct SigningGrant([u8; 32]);

impl SigningGrant {
    /// Grant one authenticated workload access to the pinned key fingerprint.
    pub const fn new(fingerprint: [u8; 32]) -> Self {
        Self(fingerprint)
    }
}

struct KeyService(Arc<dyn Signer>);

/// Mount a signing capability. Requests without the authenticated host grant fail closed.
/// The signing procedure has an explicit transport limit. Hosts requiring a smaller limit
/// can set it on this procedure after registration.
pub fn register(router: Router, signer: Arc<dyn Signer>) -> Router {
    let limits = Limits::default()
        .with_max_request_body_size(MAX_SIGN_REQUEST_BYTES)
        .with_max_message_size(MAX_SIGN_REQUEST_BYTES);
    Arc::new(KeyService(signer))
        .register(router)
        .with_route_limits(SIGNING_SERVICE_SIGN_SPEC.procedure, limits)
}

#[allow(refining_impl_trait)]
impl SigningService for KeyService {
    async fn sign(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, SignRequestView<'_>>,
    ) -> ServiceResult<SignResponse> {
        let grant = ctx
            .extensions()
            .get::<SigningGrant>()
            .ok_or_else(|| ConnectError::unauthenticated("signing authorization required"))?;
        let key = self.0.key();
        if &grant.0 != key.fingerprint() || request.key_fingerprint != key.fingerprint() {
            return Err(ConnectError::permission_denied(
                "signing key is outside the grant",
            ));
        }
        let algorithm = match request.algorithm.as_known() {
            Some(SigningAlgorithm::Es256) => Algorithm::Es256,
            Some(SigningAlgorithm::MlDsa44) => Algorithm::MlDsa44,
            Some(SigningAlgorithm::MlDsa65) => Algorithm::MlDsa65,
            Some(SigningAlgorithm::MlDsa87) => Algorithm::MlDsa87,
            _ => return Err(ConnectError::invalid_argument("invalid signing algorithm")),
        };
        if key.algorithm() != algorithm {
            return Err(ConnectError::invalid_argument(
                "signing algorithm and key disagree",
            ));
        }
        let input = match &request.input {
            Some(WireInput::Message(message)) => Input::Message(message),
            Some(WireInput::Sha256Digest(digest)) => Input::Sha256Digest(
                (*digest)
                    .try_into()
                    .map_err(|_| ConnectError::invalid_argument("invalid digest length"))?,
            ),
            None => return Err(ConnectError::invalid_argument("missing signing input")),
        };
        input.validate(algorithm).map_err(connect_error)?;
        let signature = self.0.sign(input).await.map_err(connect_error)?;
        if signature.as_bytes().len() != algorithm.signature_bytes() {
            return Err(connect_error(ErrorReason::InvalidSignature.into()));
        }
        Response::ok(SignResponse {
            signature: signature.as_bytes().to_vec().into(),
        })
    }
}

fn connect_error(error: SigningError) -> ConnectError {
    match error.reason() {
        ErrorReason::InvalidInput => ConnectError::invalid_argument("invalid signing input"),
        ErrorReason::Denied => ConnectError::permission_denied("signing denied"),
        ErrorReason::OutcomeUnknown => failure(
            ConnectError::unknown("signing outcome unknown"),
            SigningFailureReason::OutcomeUnknown,
        ),
        ErrorReason::InvalidSignature => failure(
            ConnectError::data_loss("invalid provider signature"),
            SigningFailureReason::InvalidSignature,
        ),
        _ => ConnectError::unavailable("signing provider unavailable"),
    }
}

fn failure(error: ConnectError, reason: SigningFailureReason) -> ConnectError {
    error.with_detail(ErrorDetail::from_message(
        SigningFailure::FULL_NAME,
        &SigningFailure {
            reason: reason.into(),
        },
    ))
}
