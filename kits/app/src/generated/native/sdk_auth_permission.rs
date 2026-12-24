// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_auth_permission.proto. Do not edit.

/// Validated host-neutral app permission name.
///
/// App-kit intentionally does not define product permissions. App crates and
/// domain crates own concrete permission catalogs; this type only gives those
/// catalogs a stable, low-cardinality, non-stringly representation that can be
/// shared by host adapters.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AppPermissionName(String);

const _: fn(&AppPermissionName) -> &str = AppPermissionName::as_str;

const _: fn(AppPermissionName) -> AppPermission = AppPermission::new;

const _: fn(&AppPermission) -> &AppPermissionName = AppPermission::name;
