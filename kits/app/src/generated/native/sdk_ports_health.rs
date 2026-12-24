// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_ports_health.proto. Do not edit.

/// Host-neutral downstream port health state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPortHealth {
    /// Downstream port is reachable and ready for app use.
    Ready,
    /// Downstream port is known unavailable.
    Unavailable,
    /// Downstream port has not been checked.
    Unknown,
}
