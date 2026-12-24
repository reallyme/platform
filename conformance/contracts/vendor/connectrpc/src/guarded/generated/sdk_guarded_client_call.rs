// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

// Generated from reallyme/platform/sdk/v1/connectrpc_sdk_guarded_client_call.proto. Do not edit.

impl<V> UnaryResponse<GuardedOwnedView<V>>
where
    V: ViewReborrow + ZeroizeOnDrop,
    V::Owned: ZeroizeOnDrop,
{
    /// Borrow the decoded view for at most the response owner's lifetime.
    #[must_use]
    pub fn view(&self) -> &V::Reborrowed<'_> {
        self.view_impl()
    }

    /// Consume the response and explicitly handle guarded message conversion.
    pub fn into_owned(self) -> Result<V::Owned, ConnectError> {
        self.into_owned_impl()
    }

    /// Convert the body while preserving both response metadata maps.
    pub fn into_owned_parts(
        self,
    ) -> Result<(http::HeaderMap, V::Owned, http::HeaderMap), ConnectError> {
        self.into_owned_parts_impl()
    }
}

/// Make a unary call whose returned view cannot export or clone a wire owner.
pub async fn call_unary<T, Req, V>(
    transport: &T,
    config: &ClientConfig,
    spec: Spec,
    request: Req,
    options: CallOptions,
) -> Result<UnaryResponse<GuardedOwnedView<V>>, ConnectError>
where
    T: ClientTransport,
    <T::ResponseBody as crate::http_body::Body>::Error: core::fmt::Display,
    Req: Message + JsonSerialize + ZeroizeOnDrop,
    V: ViewLifetimeParametric + ZeroizeOnDrop + Send,
    V::Owned: Message + JsonDeserialize + ZeroizeOnDrop,
{
    call_unary_impl::<T, Req, V>(transport, config, spec, request, options).await
}

/// Make a server-streaming call with guarded per-message ownership.
pub async fn call_server_stream<T, Req, V>(
    transport: &T,
    config: &ClientConfig,
    spec: Spec,
    request: Req,
    options: CallOptions,
) -> Result<ServerStream<T::ResponseBody, V>, ConnectError>
where
    T: ClientTransport,
    <T::ResponseBody as crate::http_body::Body>::Error: core::fmt::Display,
    Req: Message + JsonSerialize + ZeroizeOnDrop,
    V: ViewLifetimeParametric + ZeroizeOnDrop + Send,
    V::Owned: Message + JsonDeserialize + ZeroizeOnDrop,
{
    call_server_stream_impl::<T, Req, V>(transport, config, spec, request, options).await
}
