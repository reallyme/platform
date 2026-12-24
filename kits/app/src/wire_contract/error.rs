// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::{AppKitError, AppKitErrorReason, AppKitField};
use thiserror::Error;

include!("../generated/native/sdk_wire_contract_error.rs");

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
