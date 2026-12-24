// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppErrorCategory. Do not edit.

/// Lowercase enum literals preserve the public app-kit JSON spellings.
/// Stable app error category for public mapping layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppErrorCategory",
    try_from = "crate::app_contract::AppErrorCategory"
)]
pub enum AppErrorCategory {
    /// Caller supplied invalid input.
    InvalidRequest,
    /// Caller is not authenticated.
    Unauthenticated,
    /// Caller is authenticated but not authorized.
    PermissionDenied,
    /// Requested resource was not found.
    NotFound,
    /// Request conflicts with current state.
    Conflict,
    /// Caller or system exceeded a bounded limit.
    ResourceExhausted,
    /// Downstream port or app component is unavailable.
    Unavailable,
    /// Operation exceeded a bounded deadline.
    DeadlineExceeded,
    /// Internal app failure. Public transports must not expose details.
    Internal,
}
