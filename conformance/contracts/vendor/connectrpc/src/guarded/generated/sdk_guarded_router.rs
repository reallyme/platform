// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

// Generated from reallyme/platform/sdk/v1/connectrpc_sdk_guarded_router.proto. Do not edit.

/// Unary router adapter retaining a private wiping request owner across await.
pub struct GuardedViewHandler<F>(Arc<F>);

/// Server-streaming router adapter with the same request ownership policy.
pub struct GuardedStreamingHandler<F>(Arc<F>);

/// Adapt a generated unary handler without granting standard owned-view APIs.
pub fn view_handler_fn<F, Fut, V>(f: F) -> GuardedViewHandler<F>
where
    F: Fn(RequestContext, GuardedOwnedView<V>, CodecFormat) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<EncodedResponse, ConnectError>> + Send + 'static,
    V: ViewLifetimeParametric + ZeroizeOnDrop + Send + Sync + 'static,
{
    view_handler_fn_impl::<F, Fut, V>(f)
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
    view_streaming_handler_fn_impl::<F, Fut, V, M, B>(f)
}
