// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::io::{Error, ErrorKind, Write};
use zeroize::Zeroizing;

use super::TestHttpErrorReason;

pub(super) struct SensitiveBody {
    bytes: Zeroizing<Vec<u8>>,
    maximum: usize,
}

impl SensitiveBody {
    pub(super) fn new(maximum: usize) -> Result<Self, TestHttpErrorReason> {
        // Reserve the complete budget before copying data, so reallocations
        // cannot leave secret-bearing prefixes in freed allocations.
        let mut bytes = Zeroizing::new(Vec::new());
        bytes
            .try_reserve_exact(maximum)
            .map_err(|_| TestHttpErrorReason::AllocationFailed)?;
        Ok(Self { bytes, maximum })
    }

    pub(super) fn append(&mut self, value: &[u8]) -> Result<(), TestHttpErrorReason> {
        let length = self
            .bytes
            .len()
            .checked_add(value.len())
            .ok_or(TestHttpErrorReason::BodyTooLarge)?;
        if length > self.maximum {
            return Err(TestHttpErrorReason::BodyTooLarge);
        }
        self.bytes.extend_from_slice(value);
        Ok(())
    }
}

impl AsRef<[u8]> for SensitiveBody {
    fn as_ref(&self) -> &[u8] {
        self.bytes.as_slice()
    }
}

impl Write for SensitiveBody {
    fn write(&mut self, value: &[u8]) -> std::io::Result<usize> {
        self.append(value)
            .map_err(|_| Error::from(ErrorKind::FileTooLarge))?;
        Ok(value.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
