// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_health_readiness.proto. Do not edit.

/// Readiness watcher failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadinessWatchError {
    /// The readiness publisher was dropped.
    Closed,
}

const _: fn() -> Readiness = Readiness::new;

const _: fn(&Readiness, ReadinessState) = Readiness::set_state;

const _: fn(&Readiness, bool) = Readiness::set_ready;

const _: fn(&Readiness) = Readiness::mark_ready;

const _: fn(&Readiness) = Readiness::mark_not_ready;

const _: fn(&Readiness) -> ReadinessState = Readiness::state;

const _: fn(&Readiness) -> bool = Readiness::is_ready;

const _: fn(&Readiness) -> ReadinessWatcher = Readiness::watch;

const _: fn(&ReadinessWatcher) -> ReadinessState = ReadinessWatcher::current;
