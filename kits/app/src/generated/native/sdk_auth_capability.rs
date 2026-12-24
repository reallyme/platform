// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_auth_capability.proto. Do not edit.

/// Validated app capability name.
///
/// Capabilities describe app-exposed features or host requirements at a coarse
/// level, for example `http`, `grpc`, or `connect_rpc`. They are not product
/// permissions and must not encode user-specific or tenant-specific values.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AppCapabilityName(String);

const _: fn(&AppCapabilityName) -> &str = AppCapabilityName::as_str;

const _: fn(AppCapabilityName) -> AppCapability = AppCapability::new;

const _: fn(&AppCapability) -> &AppCapabilityName = AppCapability::name;
