// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_ports_timeout.proto. Do not edit.

/// Host-neutral downstream call timeout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppPortTimeout(Duration);

/// Port timeout validation error.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum AppPortTimeoutError {
    /// Timeout values must be non-zero.
    #[error("app port timeout must be greater than zero")]
    Zero,
}

const _: fn(Duration) -> Result<AppPortTimeout, AppPortTimeoutError> = AppPortTimeout::new;

const _: fn(AppPortTimeout) -> Duration = AppPortTimeout::duration;
