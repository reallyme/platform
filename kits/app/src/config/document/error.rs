// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

use super::super::AppConfigParseErrorReason;

include!("../../generated/native/sdk_config_document_error.rs");

impl AppConfigDocumentError {
    pub(super) const fn new(reason: AppConfigDocumentErrorReason) -> Self {
        Self {
            field: AppConfigDocumentField::Document,
            reason,
        }
    }

    pub(super) const fn with_field(mut self, field: AppConfigDocumentField) -> Self {
        self.field = field;
        self
    }

    /// Returns the reviewed config field associated with the failure.
    pub const fn field(self) -> AppConfigDocumentField {
        self.field
    }

    /// Returns the typed validation reason.
    pub const fn reason(self) -> AppConfigDocumentErrorReason {
        self.reason
    }
}
