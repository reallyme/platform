// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

include!("../generated/native/sdk_lifecycle_error.rs");

impl AppLifecycleError {
    /// Constructs a lifecycle failure.
    pub const fn new(kind: AppLifecycleErrorKind) -> Self {
        Self { kind }
    }

    /// Returns the low-cardinality failure kind.
    pub const fn kind(self) -> AppLifecycleErrorKind {
        self.kind
    }
}
