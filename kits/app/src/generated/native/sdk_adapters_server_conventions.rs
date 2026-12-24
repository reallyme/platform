// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_server_conventions.proto. Do not edit.

/// Host-neutral policy surface for server-host adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerAdapterConventions;

impl ServerAdapterConventions {
    /// App server adapters should not own process lifecycle.
    pub const APP_OWNS_PROCESS_LIFECYCLE: bool = false;
}
