// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppErrorRetryDisposition. Do not edit.

/// Retry guidance for app errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppErrorRetryDisposition",
    try_from = "crate::app_contract::AppErrorRetryDisposition"
)]
pub enum AppErrorRetryDisposition {
    /// Retrying without a state/config/input change is not expected to help.
    NotRetryable,
    /// Retrying later may succeed.
    Retryable,
}
