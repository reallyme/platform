// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use buffa::sensitive::ZeroizeOnDrop;
use buffa::{DecodeError, MessageView};

/// A request borrowing a cleanup-aware view and its transport-owned wire buffer.
///
/// The view family is explicit: guarded messages intentionally do not implement
/// the standard shared-wire `HasMessageView` contract.
pub struct ServiceRequest<'a, V: ZeroizeOnDrop> {
    view: &'a V,
    body: &'a [u8],
}

impl<'a, V: ZeroizeOnDrop> ServiceRequest<'a, V> {
    /// Bind a decoded view to its wire buffer for the handler's call frame.
    pub fn from_parts(view: &'a V, body: &'a [u8]) -> Self {
        Self { view, body }
    }

    /// Borrow the decoded view without exporting an owning wire handle.
    #[must_use]
    pub fn view(&self) -> &'a V {
        self.view
    }

    /// Borrow the protobuf wire bytes for the duration of this request.
    #[must_use]
    pub fn bytes(&self) -> &'a [u8] {
        self.body
    }

    /// Materialize a message using its generated wiping field owners.
    ///
    /// Conversion remains fallible for manually assembled views and allocation
    /// limits; a transport boundary must not turn those failures into panics.
    pub fn to_owned_message<'wire>(&self) -> Result<V::Owned, DecodeError>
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
