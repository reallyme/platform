// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

include!("generated/native/sdk_error.rs");

impl S3StorageError {
    /// Constructs a typed S3 storage error.
    pub const fn new(reason: S3StorageErrorReason) -> Self {
        Self { reason }
    }
}
