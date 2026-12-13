// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use crate::codec::JsonDeserialize;
use crate::handler::{BoxFuture, ViewHandler, ViewStreamingHandler};
use crate::{
    CodecFormat, ConnectError, Encodable, EncodedResponse, RequestContext, ServiceResult,
    ServiceStream,
};
use buffa::sensitive::{GuardedOwnedView, ZeroizeOnDrop};
use buffa::view::OwnedView;
use buffa::{Message, ViewLifetimeParametric};
use bytes::Bytes;
use std::future::Future;
use std::sync::Arc;

/// Unary router adapter retaining a private wiping request owner across await.
pub struct GuardedViewHandler<F>(Arc<F>);

impl<F, Fut, V> ViewHandler<V> for GuardedViewHandler<F>
where
    F: Fn(RequestContext, GuardedOwnedView<V>, CodecFormat) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<EncodedResponse, ConnectError>> + Send + 'static,
    V: ViewLifetimeParametric + ZeroizeOnDrop + Send + Sync + 'static,
    V::Owned: JsonDeserialize,
{
    fn supports_codec(&self, codec: CodecFormat) -> bool {
        codec == CodecFormat::Proto
    }

    fn call(
        &self,
        ctx: RequestContext,
        request: OwnedView<V>,
        format: CodecFormat,
    ) -> BoxFuture<'static, Result<EncodedResponse, ConnectError>> {
        self.call_wire(ctx, request.into_bytes(), format)
    }

    fn call_wire(
        &self,
        ctx: RequestContext,
        wire: Bytes,
        format: CodecFormat,
    ) -> BoxFuture<'static, Result<EncodedResponse, ConnectError>> {
        let f = Arc::clone(&self.0);
        Box::pin(async move {
            if format != CodecFormat::Proto {
                return Err(ConnectError::unimplemented(
                    "guarded transport requires the protobuf codec",
                ));
            }
            let owner = GuardedOwnedView::decode(
                &wire,
                &ctx.decode_options().clone().reject_unknown_fields(),
            )
            .map_err(super::view_error)?;
            drop(wire);
            f(ctx, owner, format).await
        })
    }
}

/// Adapt a generated unary handler without granting standard owned-view APIs.
pub fn view_handler_fn<F, Fut, V>(f: F) -> GuardedViewHandler<F>
where
    F: Fn(RequestContext, GuardedOwnedView<V>, CodecFormat) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<EncodedResponse, ConnectError>> + Send + 'static,
    V: ViewLifetimeParametric + ZeroizeOnDrop + Send + Sync + 'static,
{
    GuardedViewHandler(Arc::new(f))
}

/// Server-streaming router adapter with the same request ownership policy.
pub struct GuardedStreamingHandler<F>(Arc<F>);

impl<F, Fut, V, M, B> ViewStreamingHandler<V, M> for GuardedStreamingHandler<F>
where
    F: Fn(RequestContext, GuardedOwnedView<V>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ServiceResult<ServiceStream<B>>> + Send + 'static,
    V: ViewLifetimeParametric + ZeroizeOnDrop + Send + Sync + 'static,
    V::Owned: JsonDeserialize,
    M: Message + Send + 'static,
    B: Encodable<M> + Send + 'static,
{
    type Item = B;

    fn supports_codec(&self, codec: CodecFormat) -> bool {
        codec == CodecFormat::Proto
    }
    fn call(
        &self,
        ctx: RequestContext,
        request: OwnedView<V>,
    ) -> BoxFuture<'static, ServiceResult<ServiceStream<B>>> {
        self.call_wire(ctx, request.into_bytes(), CodecFormat::Proto)
    }

    fn call_wire(
        &self,
        ctx: RequestContext,
        wire: Bytes,
        format: CodecFormat,
    ) -> BoxFuture<'static, ServiceResult<ServiceStream<B>>> {
        let f = Arc::clone(&self.0);
        Box::pin(async move {
            if format != CodecFormat::Proto {
                return Err(ConnectError::unimplemented(
                    "guarded transport requires the protobuf codec",
                ));
            }
            let owner = GuardedOwnedView::decode(
                &wire,
                &ctx.decode_options().clone().reject_unknown_fields(),
            )
            .map_err(super::view_error)?;
            drop(wire);
            f(ctx, owner).await
        })
    }
}

/// Adapt generated server-streaming handlers to wiping request owners.
pub fn view_streaming_handler_fn<F, Fut, V, M, B>(f: F) -> GuardedStreamingHandler<F>
where
    F: Fn(RequestContext, GuardedOwnedView<V>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ServiceResult<ServiceStream<B>>> + Send + 'static,
    V: ViewLifetimeParametric + ZeroizeOnDrop + Send + Sync + 'static,
    M: Message + Send + 'static,
    B: Encodable<M> + Send + 'static,
{
    GuardedStreamingHandler(Arc::new(f))
}
