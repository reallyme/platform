// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_startup_server_name.proto. Do not edit.

/// Validated server-process identity used in logs, metrics labels, and other
/// cross-cutting infrastructure surfaces.
///
/// The validation rules intentionally mirror a conservative DNS-label style
/// subset to avoid invalid or surprising values propagating into operational
/// systems.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerName(String);

const _: fn(&ServerName) -> &str = ServerName::as_str;
