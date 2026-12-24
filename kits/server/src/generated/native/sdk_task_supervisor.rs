// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_task_supervisor.proto. Do not edit.

/// Validated maximum number of tracked background tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskSetCapacity(usize);

const _: fn(usize) -> Result<TaskSetCapacity, TaskSetError> = TaskSetCapacity::new;

const _: fn(TaskSetCapacity) -> usize = TaskSetCapacity::as_usize;

const _: fn() -> BackgroundTaskSet = BackgroundTaskSet::new;

const _: fn(TaskSetCapacity) -> BackgroundTaskSet = BackgroundTaskSet::with_capacity;

const _: fn(&BackgroundTaskSet) -> ShutdownToken = BackgroundTaskSet::shutdown_token;

const _: fn(&BackgroundTaskSet) -> bool = BackgroundTaskSet::is_shutdown_requested;

const _: fn(&BackgroundTaskSet) -> usize = BackgroundTaskSet::tracked_task_count;

const _: fn(&BackgroundTaskSet) -> TaskSetCapacity = BackgroundTaskSet::task_capacity;

const _: fn(&BackgroundTaskSet) -> Option<ShutdownReason> = BackgroundTaskSet::shutdown_reason;

const _: fn(&BackgroundTaskSet, ShutdownReason) -> bool = BackgroundTaskSet::begin_shutdown;

/// Default maximum number of tracked background tasks in a task set.
pub const DEFAULT_BACKGROUND_TASK_CAPACITY: TaskSetCapacity = {
    assert!(
        DEFAULT_BACKGROUND_TASK_CAPACITY_VALUE > 0
            && DEFAULT_BACKGROUND_TASK_CAPACITY_VALUE <= MAX_BACKGROUND_TASK_CAPACITY_VALUE
    );
    TaskSetCapacity(DEFAULT_BACKGROUND_TASK_CAPACITY_VALUE)
};

/// Platform maximum number of tracked background tasks in a task set.
///
/// The task set owns one join handle per task. Keeping a reviewed maximum
/// prevents accidental unbounded lifecycle tracking in server processes.
pub const MAX_BACKGROUND_TASK_CAPACITY: TaskSetCapacity = {
    assert!(MAX_BACKGROUND_TASK_CAPACITY_VALUE > 0);
    TaskSetCapacity(MAX_BACKGROUND_TASK_CAPACITY_VALUE)
};
