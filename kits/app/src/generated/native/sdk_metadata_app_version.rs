// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_metadata_app_version.proto. Do not edit.

/// Validated app version string.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AppVersion(String);

const _: fn(&AppVersion) -> &str = AppVersion::as_str;
