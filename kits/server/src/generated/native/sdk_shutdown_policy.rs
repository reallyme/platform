// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_shutdown_policy.proto. Do not edit.

/// Policy mapping operating-system shutdown reasons to runtime shutdown modes.
///
/// The default policy preserves ReallyMe's current behavior: `SIGTERM`,
/// `CTRL+C`, and unknown shutdown reasons all use graceful shutdown. Server
/// config may explicitly choose fast behavior for local/development Ctrl-C
/// flows without changing the platform default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownPolicy {
    sigterm: ShutdownMode,
    ctrl_c: ShutdownMode,
    unknown: ShutdownMode,
}

/// Typed parse error for shutdown mode config values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownModeParseError;

/// Shutdown mode selected after a termination signal is observed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutdownMode {
    /// Graceful shutdown drains listeners, tasks, and cleanup hooks with the
    /// normal configured budgets.
    Graceful,
    /// Fast shutdown still remains bounded and cancellation-safe, but uses the
    /// runtime's fast shutdown budget so operators can explicitly request a
    /// shorter local/development interruption path.
    Fast,
}

const _: fn(ShutdownMode) -> &'static str = ShutdownMode::as_str;

const _: fn() -> ShutdownPolicy = ShutdownPolicy::graceful;

const _: fn(ShutdownPolicy, ShutdownMode) -> ShutdownPolicy = ShutdownPolicy::with_ctrl_c_mode;

const _: fn(ShutdownPolicy, ShutdownMode) -> ShutdownPolicy = ShutdownPolicy::with_sigterm_mode;

const _: fn(ShutdownPolicy, ShutdownReason) -> ShutdownMode = ShutdownPolicy::mode_for;
