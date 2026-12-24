// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_authz_permission.proto. Do not edit.

/// Strongly typed permission name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PermissionName(String);

/// Simple named permission helper for callers that do not need a richer type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedPermission {
    permission_name: PermissionName,
}

/// Permission descriptor trait.
///
/// Service or domain crates should define their own permission enums or
/// newtypes and implement this trait rather than passing raw strings through
/// authorization boundaries.
pub trait Permission: Send + Sync {
    /// Returns the stable permission name.
    fn permission_name(&self) -> &PermissionName;
}

const _: fn(&PermissionName) -> &str = PermissionName::as_str;

const _: fn(PermissionName) -> NamedPermission = NamedPermission::new;
