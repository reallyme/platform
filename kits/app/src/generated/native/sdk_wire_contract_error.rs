// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_wire_contract_error.proto. Do not edit.

/// Local validation failure; it contains no wire input or parser diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("application contract validation failed")]
pub struct AppContractError {
    reason: AppContractErrorReason,
}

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

const _: fn(AppContractError) -> AppContractErrorReason = AppContractError::reason;
