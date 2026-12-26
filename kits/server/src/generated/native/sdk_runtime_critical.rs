// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_critical.proto. Do not edit.

/// Typed validation error for a critical task readiness deadline.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("invalid critical task readiness timeout")]
pub struct CriticalTaskReadinessTimeoutError {
    reason: CriticalTaskReadinessTimeoutErrorReason,
}

/// Validated deadline for a critical task to release the readiness barrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CriticalTaskReadinessTimeout(Duration);

/// Typed failure returned when a critical task cannot report readiness.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("critical task readiness signal could not be reported")]
pub struct CriticalTaskReadySignalError {
    reason: CriticalTaskReadySignalErrorReason,
}

/// Validation reasons for a critical task readiness deadline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CriticalTaskReadinessTimeoutErrorReason {
    /// The timeout must allow at least one scheduler tick.
    MustBeGreaterThanZero,
    /// Startup must remain bounded to the reviewed platform maximum.
    ExceedsMaximum,
}

/// Stage in which a critical runtime task caused process termination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuntimeCriticalTaskFailureStage {
    /// The task failed before reporting that its required initialization completed.
    Starting,
    /// The task exited after it had reported readiness.
    Running,
}

/// Low-cardinality reason a critical runtime task terminated the process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RuntimeCriticalTaskFailureReason {
    /// The task did not report readiness before its configured deadline.
    ReadinessTimedOut,
    /// The task discarded its one-shot readiness signal without reporting readiness.
    ReadinessNotReported,
    /// The task returned successfully even though critical tasks must remain active.
    ExitedNormally,
    /// The task returned a typed operational failure.
    ExitedWithError {
        /// Low-cardinality failure kind returned by the task.
        kind: TaskExecutionErrorKind,
    },
    /// The task future was cancelled or unwound before returning a typed result.
    Aborted,
    /// The bounded supervisor event channel became unavailable unexpectedly.
    SupervisorUnavailable,
    /// The supervisor observed an impossible event ordering.
    ProtocolViolation,
}

/// Failure reasons for reporting a critical task's one-shot readiness signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CriticalTaskReadySignalErrorReason {
    /// The runtime stopped accepting lifecycle events.
    RuntimeUnavailable,
    /// The bounded lifecycle event channel had no remaining capacity.
    EventCapacityExceeded,
}

const _: fn(CriticalTaskReadinessTimeoutError) -> CriticalTaskReadinessTimeoutErrorReason =
    CriticalTaskReadinessTimeoutError::reason;

const _: fn(Duration) -> Result<CriticalTaskReadinessTimeout, CriticalTaskReadinessTimeoutError> =
    CriticalTaskReadinessTimeout::new;

const _: fn(CriticalTaskReadinessTimeout) -> Duration = CriticalTaskReadinessTimeout::as_duration;

impl RuntimeCriticalTaskFailureStage {
    /// Returns the stable structured-log value for this stage.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::Running => "running",
        }
    }
}

const _: fn(RuntimeCriticalTaskFailureReason) -> &'static str =
    RuntimeCriticalTaskFailureReason::as_str;

const _: fn(CriticalTaskReadySignalError) -> CriticalTaskReadySignalErrorReason =
    CriticalTaskReadySignalError::reason;

type CriticalTaskReadySignalMarkReadySignature =
    fn(CriticalTaskReadySignal) -> Result<(), CriticalTaskReadySignalError>;
const _: CriticalTaskReadySignalMarkReadySignature = CriticalTaskReadySignal::mark_ready;
