// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_task_error.proto. Do not edit.

/// Typed background-task execution failure.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("background task failed")]
pub struct TaskExecutionError {
    kind: TaskExecutionErrorKind,
}

/// Typed validation error for bounded task-channel helpers.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("invalid bounded task channel capacity")]
pub struct TaskChannelError {
    reason: TaskChannelValidationErrorReason,
}

/// Typed validation error for background-task set capacity.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("invalid background task set capacity")]
pub struct TaskSetError {
    reason: TaskSetValidationErrorReason,
}

/// Low-cardinality failure kinds for long-lived background tasks.
///
/// Apps should map richer internal failures into one of these stable kinds
/// before returning from a managed task. This keeps task reporting safe for
/// logs, metrics, and shutdown surfaces without leaking implementation detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskExecutionErrorKind {
    /// A required dependency became unavailable.
    DependencyUnavailable,
    /// The task encountered invalid or unsupported runtime configuration.
    InvalidConfiguration,
    /// The task failed for an internal reason that should be investigated.
    Internal,
    /// A bounded operation did not complete before its deadline.
    TimedOut,
}

/// Validation failures for bounded task-channel helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskChannelValidationErrorReason {
    /// The value must be greater than zero.
    MustBeGreaterThanZero,
}

/// Validation failures for background-task set sizing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskSetValidationErrorReason {
    /// The value must be greater than zero.
    MustBeGreaterThanZero,
    /// The value must be less than or equal to the configured maximum.
    MustBeLessThanOrEqualToMaximum,
}

impl TaskExecutionErrorKind {
    /// Returns the stable structured-log value for this failure kind.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DependencyUnavailable => "dependency_unavailable",
            Self::InvalidConfiguration => "invalid_configuration",
            Self::Internal => "internal",
            Self::TimedOut => "timed_out",
        }
    }
}

const _: fn(TaskExecutionErrorKind) -> TaskExecutionError = TaskExecutionError::new;

const _: fn(TaskExecutionError) -> TaskExecutionErrorKind = TaskExecutionError::kind;

const _: fn(TaskChannelValidationErrorReason) -> TaskChannelError = TaskChannelError::new;

const _: fn(TaskChannelError) -> TaskChannelValidationErrorReason = TaskChannelError::reason;

const _: fn(TaskSetValidationErrorReason) -> TaskSetError = TaskSetError::new;

const _: fn(TaskSetError) -> TaskSetValidationErrorReason = TaskSetError::reason;
