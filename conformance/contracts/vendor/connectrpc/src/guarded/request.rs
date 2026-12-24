// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use buffa::sensitive::ZeroizeOnDrop;
use buffa::{DecodeError, MessageView};

include!("generated/sdk_guarded_request.rs");

impl<'a, V: ZeroizeOnDrop> ServiceRequest<'a, V> {
    fn from_parts_impl(view: &'a V, body: &'a [u8]) -> Self {
        Self { view, body }
    }

    fn to_owned_message_impl<'wire>(&self) -> Result<V::Owned, DecodeError>
    where
        V: MessageView<'wire>,
        V::Owned: ZeroizeOnDrop,
    {
        self.view.to_owned_message()
    }
}

impl<'a, V: ZeroizeOnDrop> core::ops::Deref for ServiceRequest<'a, V> {
    type Target = V;

    fn deref(&self) -> &V {
        self.view
    }
}

impl<'a, V: ZeroizeOnDrop> core::fmt::Debug for ServiceRequest<'a, V> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str("ServiceRequest([REDACTED])")
    }
}
