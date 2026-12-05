// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: AGPL-3.0-only
//
// Alternative commercial licensing is available from ReallyMe Technologies Limited.
// See LICENSE.md for details.

use super::guarded;
use crate::error::ErrorReason;

const SOURCE: &str = r#"
pub const SPEC: ::connectrpc::Spec =
    ::connectrpc::Spec::server("/fixture.Service/Query", ::connectrpc::StreamType::Unary);
pub type OwnedReplyView = ::buffa::view::OwnedView<crate::proto::__buffa::view::ReplyView<'static>>;
pub trait Service {
    fn call(&self, request: ::connectrpc::ServiceRequest<'_, crate::proto::Query>);
}
fn dispatch() {
    let body = ::connectrpc::dispatcher::codegen::request_proto_bytes::<crate::proto::Query>(request, format)?;
    let request = ::connectrpc::ServiceRequest::<crate::proto::Query>::from_parts(&view, &body);
    let response = ::connectrpc::client::call_unary(transport, config, spec, request, options);
}
"#;

#[test]
fn guarded_types_and_constructor_share_the_borrowed_message_view() -> Result<(), ErrorReason> {
    let generated = guarded(SOURCE)?;
    assert!(generated.contains("::buffa::sensitive::GuardedOwnedView"));
    assert!(generated.contains("::connectrpc::guarded::ServiceRequest"));
    assert!(generated.contains("crate::proto::__buffa::view::QueryView<'_>"));
    assert!(!generated.contains("::buffa::view::OwnedView"));
    assert!(!generated.contains("::connectrpc::ServiceRequest"));
    Ok(())
}

#[test]
fn dispatch_preserves_limits_and_selects_guarded_client() -> Result<(), ErrorReason> {
    let generated = guarded(SOURCE)?;
    assert!(generated.contains(".with_guarded_payload()"));
    assert!(generated.contains("::connectrpc::guarded::request_proto_bytes"));
    assert!(generated.contains("ctx.decode_options()"));
    assert!(generated.contains("::connectrpc::client::guarded::call_unary"));
    Ok(())
}

#[test]
fn router_and_response_encoders_select_guarded_owners() -> Result<(), ErrorReason> {
    let extra = r#"
fn router() {
    ::connectrpc::view_handler_fn(|ctx, req, fmt| {});
    ::connectrpc::view_streaming_handler_fn(|ctx, req| {});
    ::connectrpc::__codegen::encode_view_body(req.reborrow(), format);
    ::connectrpc::__codegen::encode_view_body_segments(req.reborrow(), req.bytes(), format);
}
"#;
    let generated = guarded(&(SOURCE.to_owned() + extra))?;
    assert!(generated.contains("::connectrpc::guarded::view_handler_fn"));
    assert!(generated.contains("::connectrpc::guarded::view_streaming_handler_fn"));
    assert!(generated.contains("::connectrpc::guarded::encode_view_body"));
    assert!(generated.contains("::connectrpc::guarded::encode_view_body_segments"));
    assert!(!generated.contains("reborrow()"));
    Ok(())
}

#[test]
fn streaming_clients_do_not_require_the_shared_wire_message_trait() -> Result<(), ErrorReason> {
    let input = SOURCE.replace("call_unary", "call_server_stream")
        + "pub type Stream = ::connectrpc::client::ServerStream<Body, View>;";
    let generated = guarded(&input)?;
    assert!(generated.contains("::connectrpc::client::guarded::call_server_stream"));
    assert!(generated.contains("::connectrpc::client::guarded::ServerStream"));
    Ok(())
}

#[test]
fn unknown_client_shape_is_rejected_instead_of_retaining_shared_ownership() {
    assert!(matches!(
        guarded(&SOURCE.replace("call_unary", "call_future_shape")),
        Err(ErrorReason::Contract)
    ));
}

#[test]
fn malformed_rust_and_changed_request_contracts_fail_closed() {
    assert!(matches!(guarded("fn {"), Err(ErrorReason::Syntax)));
    assert!(matches!(
        guarded(&SOURCE.replace(
            "ServiceRequest<'_, crate::proto::Query>",
            "ServiceRequest<'_, [u8; 32]>"
        )),
        Err(ErrorReason::Contract)
    ));
    assert!(matches!(
        guarded(&SOURCE.replace("(request, format)?", "(request, format, added)?")),
        Err(ErrorReason::Contract)
    ));
    assert!(matches!(
        guarded("pub struct Unrecognized;"),
        Err(ErrorReason::Contract)
    ));
}

#[test]
fn qualified_view_paths_preserve_nested_messages() -> Result<(), ErrorReason> {
    let generated =
        guarded(&SOURCE.replace("crate::proto::Query", "::imported::proto::outer::Query"))?;
    assert!(generated.contains("::imported::proto::outer::__buffa::view::QueryView<'_>"));
    Ok(())
}

#[test]
fn documentation_points_to_the_guarded_owner_without_duplicating_its_name()
-> Result<(), ErrorReason> {
    let generated = guarded(
        &(SOURCE.to_owned()
            + r#"
/// Uses [`OwnedView`](::buffa::view::OwnedView), reborrow(), and zero-copy storage.
pub struct Documentation;
"#),
    )?;
    assert!(generated.contains("::buffa::sensitive::GuardedOwnedView"));
    assert!(!generated.contains("GuardedGuardedOwnedView"));
    Ok(())
}
