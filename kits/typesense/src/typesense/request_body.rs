// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Retain one cleanup-owned body for the entire lifetime of a request and its retries.

use std::io::{Error, ErrorKind, Write};

use bytes::Bytes;
use zeroize::Zeroizing;

use super::{TypesenseError, TypesenseResult, TypesenseTransportReason};

// A count bound alone cannot limit the size of caller-defined documents.
// Enforce the budget during serialization, including NDJSON line endings.
const MAX_REQUEST_BYTES: usize = 64 * 1024 * 1024;

#[derive(Default)]
pub(super) struct DocumentBuffer(Zeroizing<Vec<u8>>);

impl DocumentBuffer {
    pub(super) fn finish(self) -> Bytes {
        Bytes::from_owner(self.0)
    }

    pub(super) fn finish_line(&mut self) -> TypesenseResult<()> {
        self.write_all(b"\n").map_err(|_| serialization_failed())
    }
}

impl Write for DocumentBuffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let required = self
            .0
            .len()
            .checked_add(bytes.len())
            .filter(|size| *size <= MAX_REQUEST_BYTES)
            .ok_or_else(|| Error::from(ErrorKind::FileTooLarge))?;
        if required > self.0.capacity() {
            // Vec growth may free the previous plaintext allocation before
            // its owner can erase it. Transfer explicitly and wipe on drop.
            let doubled = self
                .0
                .capacity()
                .checked_mul(2)
                .unwrap_or(MAX_REQUEST_BYTES);
            let capacity = doubled.clamp(256, MAX_REQUEST_BYTES).max(required);
            let mut next = Zeroizing::new(Vec::new());
            next.try_reserve_exact(capacity)
                .map_err(|_| Error::from(ErrorKind::OutOfMemory))?;
            next.extend_from_slice(&self.0);
            self.0 = next;
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn serialization_failed() -> TypesenseError {
    TypesenseError::Transport {
        reason: TypesenseTransportReason::RequestSerializationFailed,
    }
}

include!("../generated/document_codec.rs");

#[cfg(test)]
#[path = "request_body_tests.rs"]
mod tests;
