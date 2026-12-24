// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use super::super::{ServerStream as SharedServerStream, StreamEnd};
use crate::ConnectError;
use crate::codec::JsonDeserialize;
use crate::http_body::Body;
use buffa::sensitive::{GuardedOwnedView, ZeroizeOnDrop};
use buffa::{DecodeOptions, Message, MessageView, ViewLifetimeParametric};
use bytes::Bytes;

include!("../guarded/generated/sdk_guarded_client_stream.rs");

impl<B, V> ServerStream<B, V> {
    pub(super) fn new(inner: SharedServerStream<B, V>, decode: DecodeOptions) -> Self {
        Self { inner, decode }
    }
}

impl<B, V> ServerStream<B, V>
where
    B: Body<Data = Bytes> + Unpin,
    B::Error: core::fmt::Display,
    V: ViewLifetimeParametric + ZeroizeOnDrop + Send,
    V::Owned: Message + JsonDeserialize + ZeroizeOnDrop,
{
    fn headers_impl(&self) -> &http::HeaderMap {
        self.inner.headers()
    }

    async fn message_impl<M>(&mut self) -> Result<Option<GuardedOwnedView<V>>, ConnectError>
    where
        V: MessageView<'static, Owned = M>,
        M: Message + JsonDeserialize + ZeroizeOnDrop,
    {
        if let Some(end) = &self.inner.end {
            return end.replay();
        }
        match self.inner.next_payload_or_end().await {
            Ok(body) => match GuardedOwnedView::decode(&body, &self.decode) {
                Ok(owner) => Ok(Some(owner)),
                Err(error) => self.finish_error(crate::guarded::response_view_error(error)),
            },
            Err(mut end) => {
                end.attach_metadata(&self.inner.headers);
                self.inner.end.get_or_insert(end).replay()
            }
        }
    }

    fn finish_error<M>(&mut self, error: ConnectError) -> Result<Option<M>, ConnectError> {
        let mut end = StreamEnd::from(error);
        end.attach_metadata(&self.inner.headers);
        self.inner.end.get_or_insert(end).replay()
    }

    fn trailers_impl(&self) -> Option<&http::HeaderMap> {
        self.inner.trailers()
    }

    fn error_impl(&self) -> Option<&ConnectError> {
        self.inner.error()
    }
}

impl<B, V> core::fmt::Debug for ServerStream<B, V> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str("ServerStream([REDACTED])")
    }
}
