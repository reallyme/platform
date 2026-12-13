// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use zeroize::ZeroizeOnDrop;

use super::{AuthenticatedPrincipal, Principal, PrincipalId, PrincipalKind};
use crate::authn::{AuthnError, AuthnErrorKind, PrincipalIdValidationErrorReason};

#[test]
fn principal_id_validation_is_typed() {
    assert_eq!(
        PrincipalId::new(""),
        Err(AuthnError::invalid_principal_id(
            PrincipalIdValidationErrorReason::Empty
        ))
    );
    assert_eq!(
        PrincipalId::new("bad id"),
        Err(AuthnError::invalid_principal_id(
            PrincipalIdValidationErrorReason::InvalidCharacters
        ))
    );
    assert_eq!(
        PrincipalId::new("a".repeat(129)),
        Err(AuthnError::invalid_principal_id(
            PrincipalIdValidationErrorReason::TooLong
        ))
    );
}

#[test]
fn principal_model_distinguishes_anonymous_and_authenticated() {
    let principal_id = PrincipalId::new("service-api").expect("valid principal id");
    let authenticated = Principal::Authenticated(AuthenticatedPrincipal::new(
        principal_id,
        PrincipalKind::Service,
    ));

    assert!(Principal::Anonymous.is_anonymous());
    assert!(!Principal::Anonymous.is_authenticated());
    assert!(authenticated.is_authenticated());
    assert_eq!(
        authenticated
            .authenticated()
            .expect("authenticated principal should exist")
            .kind(),
        PrincipalKind::Service
    );
}

#[test]
fn principal_id_errors_do_not_leak_raw_values() {
    let error = PrincipalId::new("bad id").expect_err("principal id should be invalid");

    assert_eq!(
        error.kind(),
        AuthnErrorKind::InvalidPrincipalId(PrincipalIdValidationErrorReason::InvalidCharacters)
    );
    assert_eq!(error.to_string(), "authentication infrastructure failed");
}

#[test]
fn principal_debug_redacts_the_identifier_through_the_full_model() {
    const ID: &str = "user:private-identifier";

    fn require_zeroize_on_drop<T: ZeroizeOnDrop>(_: &T) {}

    let id = PrincipalId::new(ID).expect("valid principal id");
    require_zeroize_on_drop(&id);
    assert_eq!(id.as_str(), ID);
    assert_eq!(format!("{id:?}"), "PrincipalId([REDACTED])");
    let authenticated = AuthenticatedPrincipal::new(id, PrincipalKind::User);
    require_zeroize_on_drop(&authenticated);
    let principal = Principal::Authenticated(authenticated);
    require_zeroize_on_drop(&principal);
    let debug = format!("{principal:#?}");
    assert!(debug.contains("[REDACTED]"));
    assert!(!debug.contains(ID));
}
