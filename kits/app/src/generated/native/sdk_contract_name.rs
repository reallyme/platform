// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_contract_name.proto. Do not edit.

/// Validated app contract name.
///
/// Contract names identify capability-owned DTO/RPC contracts such as
/// `reallyme-api-contract` or `reallyme-handle-contract`. They are deployment
/// stable, low-cardinality names and must never encode tenant, user, request,
/// handle, or environment-specific values.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AppContractName(String);

const _: fn(&AppContractName) -> &str = AppContractName::as_str;
