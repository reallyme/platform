// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: AGPL-3.0-only
//
// Alternative commercial licensing is available from ReallyMe Technologies Limited.
// See LICENSE.md for details.

use crate::error::ErrorReason;
use syn::visit_mut::{self, VisitMut};
use syn::{GenericArgument, Path, PathArguments, Type, parse_quote};

#[derive(Default)]
struct Guarded {
    requests: usize,
    calls: usize,
    specs: usize,
    invalid: bool,
}

fn names(path: &Path) -> Vec<String> {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect()
}

fn replace(path: &mut Path, mut replacement: Path) {
    if let (Some(old), Some(new)) = (path.segments.last(), replacement.segments.last_mut()) {
        new.arguments = old.arguments.clone();
    }
    *path = replacement;
}

fn borrowed_type(value: &Type) -> Result<Type, ErrorReason> {
    let Type::Path(value) = value else {
        return Err(ErrorReason::Contract);
    };
    if value.qself.is_some() {
        return Err(ErrorReason::Contract);
    }
    let mut path = value.path.clone();
    let last = path.segments.pop().ok_or(ErrorReason::Contract)?;
    if !matches!(last.arguments, PathArguments::None) {
        return Err(ErrorReason::Contract);
    }
    let name = syn::parse_str::<syn::Ident>(&(last.ident.to_string() + "View"))
        .map_err(|_| ErrorReason::Contract)?;
    path.segments.push(parse_quote!(__buffa));
    path.segments.push(parse_quote!(view));
    path.segments.push(parse_quote!(#name<'_>));
    Ok(Type::Path(syn::TypePath {
        attrs: value.attrs.clone(),
        qself: None,
        path,
    }))
}

impl VisitMut for Guarded {
    fn visit_path_mut(&mut self, path: &mut Path) {
        let parts = names(path);
        let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
        match refs.as_slice() {
            ["buffa", "view", "OwnedView"] => {
                replace(path, parse_quote!(::buffa::sensitive::GuardedOwnedView));
            }
            ["connectrpc", "ServiceRequest", ..] => {
                // Associated constructor paths and type paths carry their
                // generic arguments on the same segment, but only type paths
                // have the leading request lifetime argument.
                let Some(segment) = path.segments.iter_mut().nth(1) else {
                    self.invalid = true;
                    return;
                };
                if let PathArguments::AngleBracketed(arguments) = &mut segment.arguments {
                    for argument in &mut arguments.args {
                        if let GenericArgument::Type(value) = argument {
                            match borrowed_type(value) {
                                Ok(view) => *value = view,
                                Err(_) => self.invalid = true,
                            }
                        }
                    }
                } else {
                    self.invalid = true;
                }
                path.segments.insert(1, parse_quote!(guarded));
                self.requests += 1;
            }
            ["connectrpc", "view_handler_fn"] => {
                replace(path, parse_quote!(::connectrpc::guarded::view_handler_fn));
            }
            ["connectrpc", "view_streaming_handler_fn"] => {
                replace(
                    path,
                    parse_quote!(::connectrpc::guarded::view_streaming_handler_fn),
                );
            }
            ["connectrpc", "__codegen", "encode_view_body"] => {
                replace(path, parse_quote!(::connectrpc::guarded::encode_view_body));
            }
            ["connectrpc", "__codegen", "encode_view_body_segments"] => {
                replace(
                    path,
                    parse_quote!(::connectrpc::guarded::encode_view_body_segments),
                );
            }
            [
                "connectrpc",
                "dispatcher",
                "codegen",
                "decode_borrowed_request_view",
            ] => {
                replace(
                    path,
                    parse_quote!(::connectrpc::guarded::decode_borrowed_request_view),
                );
            }
            ["connectrpc", "dispatcher", "codegen", "request_proto_bytes"] => {
                replace(
                    path,
                    parse_quote!(::connectrpc::guarded::request_proto_bytes),
                );
            }
            [
                "connectrpc",
                "client",
                "call_unary" | "call_server_stream" | "ServerStream",
            ] => {
                path.segments.insert(2, parse_quote!(guarded));
                self.calls += 1;
            }
            ["connectrpc", "client", name] if name.starts_with("call_") => {
                self.invalid = true;
            }
            _ => {}
        }
        visit_mut::visit_path_mut(self, path);
    }

    fn visit_expr_call_mut(&mut self, node: &mut syn::ExprCall) {
        visit_mut::visit_expr_call_mut(self, node);
        let syn::Expr::Path(function) = &*node.func else {
            return;
        };
        if names(&function.path) != ["connectrpc", "guarded", "request_proto_bytes"] {
            return;
        }
        if node.args.len() != 2 {
            self.invalid = true;
            return;
        }
        node.args.push(parse_quote!(ctx.decode_options()));
    }

    fn visit_item_const_mut(&mut self, item: &mut syn::ItemConst) {
        visit_mut::visit_item_const_mut(self, item);
        let Type::Path(kind) = item.ty.as_ref() else {
            return;
        };
        if names(&kind.path) == ["connectrpc", "Spec"] {
            let value = &item.expr;
            *item.expr = parse_quote!((#value).with_guarded_payload());
            self.specs += 1;
        }
    }

    fn visit_expr_method_call_mut(&mut self, node: &mut syn::ExprMethodCall) {
        if node.method == "reborrow" {
            node.method = parse_quote!(view);
        }
        visit_mut::visit_expr_method_call_mut(self, node);
    }

    fn visit_attribute_mut(&mut self, attribute: &mut syn::Attribute) {
        if !attribute.path().is_ident("doc") {
            return;
        }
        let syn::Meta::NameValue(value) = &mut attribute.meta else {
            return;
        };
        let syn::Expr::Lit(value) = &mut value.value else {
            return;
        };
        let syn::Lit::Str(text) = &mut value.lit else {
            return;
        };
        let guarded = text
            .value()
            .replace("OwnedView", "GuardedOwnedView")
            .replace(
                "::buffa::view::GuardedOwnedView",
                "::buffa::sensitive::GuardedOwnedView",
            )
            .replace(
                "::connectrpc::ServiceRequest",
                "::connectrpc::guarded::ServiceRequest",
            )
            .replace("reborrow()", "view()")
            .replace("HasMessageView", "MessageView")
            .replace(
                "ServiceRequest<'_ , Req>",
                "ServiceRequest<'_ , ReqView<'_>>",
            )
            .replace("ServiceRequest<'_, Req>", "ServiceRequest<'_, ReqView<'_>>")
            .replace(".to_owned_message()`", ".to_owned_message()?`")
            .replace("zero-copy", "guarded")
            .replace("without copying", "with a wiping wire owner");
        *text = syn::LitStr::new(&guarded, text.span());
    }
}

pub fn guarded(source: &str) -> Result<String, ErrorReason> {
    let mut file = syn::parse_file(source).map_err(|_| ErrorReason::Syntax)?;
    let mut adapter = Guarded::default();
    adapter.visit_file_mut(&mut file);
    if adapter.invalid || adapter.requests == 0 || adapter.calls == 0 || adapter.specs == 0 {
        return Err(ErrorReason::Contract);
    }
    Ok(prettyplease::unparse(&file))
}

#[cfg(test)]
#[path = "adapt_tests.rs"]
mod tests;
