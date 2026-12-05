// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use buffa::sensitive::{ZeroizeOnDrop, Zeroizing};
use bytes::Bytes;
use core::ops::Deref;
use zeroize::Zeroize;

use crate::ConnectError;

/// Owns application-managed wire bytes before protobuf decoding. Growing the
/// buffer must replace its allocation so the previous copy is wiped on drop.
#[derive(Default)]
pub(crate) struct WipingBuffer(Zeroizing<Vec<u8>>);

impl ZeroizeOnDrop for WipingBuffer {}

impl WipingBuffer {
    pub(crate) fn append(&mut self, fragment: &[u8]) -> Result<(), ConnectError> {
        let required = self
            .len()
            .checked_add(fragment.len())
            .ok_or_else(buffer_error)?;
        if required > self.0.capacity() {
            let capacity = self.0.capacity().checked_mul(2).unwrap_or(required);
            let mut replacement = Zeroizing::new(Vec::new());
            replacement
                .try_reserve_exact(capacity.max(required))
                .map_err(|_| buffer_error())?;
            replacement.extend_from_slice(&self.0);
            self.0 = replacement;
        }
        self.0.extend_from_slice(fragment);
        Ok(())
    }

    pub(crate) fn into_bytes(self) -> Bytes {
        Bytes::from_owner(self)
    }

    pub(crate) fn discard_prefix(&mut self, length: usize) -> Result<(), ConnectError> {
        let remaining = self.len().checked_sub(length).ok_or_else(buffer_error)?;
        self.0.copy_within(length.., 0);
        self.0[remaining..].zeroize();
        self.0.truncate(remaining);
        Ok(())
    }
}

impl Deref for WipingBuffer {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl AsRef<[u8]> for WipingBuffer {
    fn as_ref(&self) -> &[u8] {
        self
    }
}

pub(crate) fn wiping_bytes(fragment: &[u8]) -> Result<Bytes, ConnectError> {
    let mut buffer = WipingBuffer::default();
    buffer.append(fragment)?;
    Ok(buffer.into_bytes())
}

#[cfg(test)]
#[path = "buffer_tests.rs"]
mod tests;

fn buffer_error() -> ConnectError {
    ConnectError::resource_exhausted("wire buffer capacity exceeded")
}
