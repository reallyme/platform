// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

include!("../generated/native/sdk_task_error.rs");

impl TaskExecutionError {
    /// Creates a typed background-task execution failure.
    pub const fn new(kind: TaskExecutionErrorKind) -> Self {
        Self { kind }
    }

    /// Returns the low-cardinality failure kind.
    pub const fn kind(self) -> TaskExecutionErrorKind {
        self.kind
    }
}

impl TaskChannelError {
    /// Creates a typed channel-capacity validation failure.
    pub const fn new(reason: TaskChannelValidationErrorReason) -> Self {
        Self { reason }
    }

    /// Returns the validation failure reason.
    pub const fn reason(self) -> TaskChannelValidationErrorReason {
        self.reason
    }
}

impl TaskSetError {
    /// Creates a typed task-set capacity validation failure.
    pub const fn new(reason: TaskSetValidationErrorReason) -> Self {
        Self { reason }
    }

    /// Returns the validation failure reason.
    pub const fn reason(self) -> TaskSetValidationErrorReason {
        self.reason
    }
}
