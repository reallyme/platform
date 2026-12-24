// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_task_channel.proto. Do not edit.

/// Validated capacity for bounded background-task channels.
///
/// Service code should prefer explicit bounded channels for coordination with
/// long-lived tasks so queue growth remains reviewable and memory usage stays
/// bounded under backpressure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskChannelCapacity(usize);

const _: fn(usize) -> Result<TaskChannelCapacity, TaskChannelError> = TaskChannelCapacity::new;

const _: fn(TaskChannelCapacity) -> usize = TaskChannelCapacity::as_usize;
