// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_startup_task_name.proto. Do not edit.

/// Validated identifier for long-lived background tasks.
///
/// Task names flow into logs, traces, and shutdown diagnostics, so they use the
/// same conservative character set as server names. Keeping the surface narrow
/// avoids surprising values propagating into operational tooling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskName(String);

const _: fn(&TaskName) -> &str = TaskName::as_str;
