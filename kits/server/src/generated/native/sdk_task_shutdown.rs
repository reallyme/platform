// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_task_shutdown.proto. Do not edit.

/// Validated graceful-shutdown deadline for draining background tasks.
///
/// The timeout must be explicit and non-zero so callers cannot accidentally
/// request an immediate abort path when they intended a graceful drain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownTimeout(Duration);

const _: fn() -> ShutdownController = ShutdownController::new;

const _: fn(&ShutdownController) -> ShutdownToken = ShutdownController::token;

const _: fn(&ShutdownController) -> bool = ShutdownController::is_shutdown_requested;

const _: fn(&ShutdownController) -> Option<ShutdownReason> = ShutdownController::shutdown_reason;

const _: fn(&ShutdownController, ShutdownReason) -> bool = ShutdownController::begin_shutdown;

const _: fn(&ShutdownToken) -> bool = ShutdownToken::is_shutdown_requested;

const _: fn(&ShutdownToken) -> Option<ShutdownReason> = ShutdownToken::shutdown_reason;

const _: fn(Duration) -> Result<ShutdownTimeout, ShutdownError> = ShutdownTimeout::new;

const _: fn(&ShutdownTimeout) -> Duration = ShutdownTimeout::as_duration;
