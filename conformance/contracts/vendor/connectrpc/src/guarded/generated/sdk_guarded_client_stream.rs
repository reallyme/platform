// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

// Generated from reallyme/platform/sdk/v1/connectrpc_sdk_guarded_client_stream.proto. Do not edit.

/// A bounded streaming response with private wiping owners for retained messages.
pub struct ServerStream<B, V> {
    inner: SharedServerStream<B, V>,
    decode: DecodeOptions,
}

impl<B, V> ServerStream<B, V>
where
    B: Body<Data = Bytes> + Unpin,
    B::Error: core::fmt::Display,
    V: ViewLifetimeParametric + ZeroizeOnDrop + Send,
    V::Owned: Message + JsonDeserialize + ZeroizeOnDrop,
{
    /// Response headers are available before the first message is consumed.
    #[must_use]
    pub fn headers(&self) -> &http::HeaderMap {
        self.headers_impl()
    }

    /// Decode the next message without requiring the shared-wire message trait.
    /// Terminal errors, including failed guarded admission, remain sticky.
    pub async fn message<M>(&mut self) -> Result<Option<GuardedOwnedView<V>>, ConnectError>
    where
        V: MessageView<'static, Owned = M>,
        M: Message + JsonDeserialize + ZeroizeOnDrop,
    {
        self.message_impl::<M>().await
    }

    /// Trailing metadata is retained for clean and failed terminal outcomes.
    #[must_use]
    pub fn trailers(&self) -> Option<&http::HeaderMap> {
        self.trailers_impl()
    }

    /// Inspect the same terminal error returned by subsequent message calls.
    #[must_use]
    pub fn error(&self) -> Option<&ConnectError> {
        self.error_impl()
    }
}
