// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::{AppKitError, AppKitErrorReason, AppKitField};
use thiserror::Error;

/// Safe reason a protobuf application contract could not become a domain value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppContractErrorReason {
    /// A required nested message was absent.
    MissingField,
    /// A required enum was unspecified or unknown.
    InvalidEnum,
    /// A domain invariant rejected the value.
    InvalidValue {
        /// The logical field that failed validation.
        field: AppKitField,
        /// The safe domain validation reason.
        reason: AppKitErrorReason,
    },
}

/// Local validation failure; it contains no wire input or parser diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("application contract validation failed")]
pub struct AppContractError {
    reason: AppContractErrorReason,
}

impl AppContractError {
    /// Returns the safe validation reason.
    pub const fn reason(self) -> AppContractErrorReason {
        self.reason
    }

    pub(super) const fn missing() -> Self {
        Self {
            reason: AppContractErrorReason::MissingField,
        }
    }

    pub(super) const fn invalid_enum() -> Self {
        Self {
            reason: AppContractErrorReason::InvalidEnum,
        }
    }
}

impl From<AppKitError> for AppContractError {
    fn from(error: AppKitError) -> Self {
        Self {
            reason: AppContractErrorReason::InvalidValue {
                field: error.field(),
                reason: error.reason(),
            },
        }
    }
}
