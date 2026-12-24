// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

use super::AppKitField;

include!("../generated/native/sdk_error_kit.rs");

impl AppKitError {
    /// Constructs an app-kit validation error.
    pub const fn new(field: AppKitField, reason: AppKitErrorReason) -> Self {
        Self { field, reason }
    }

    /// Returns the field that failed validation.
    pub const fn field(self) -> AppKitField {
        self.field
    }

    /// Returns the typed validation reason.
    pub const fn reason(self) -> AppKitErrorReason {
        self.reason
    }
}
