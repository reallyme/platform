// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_observability_logging.proto. Do not edit.

/// Low-cardinality infrastructure error kind used in structured logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// Configuration or startup validation failure.
    Configuration,
    /// Transport-layer failure.
    Transport,
    /// Timeout or deadline exhaustion.
    Timeout,
    /// Authentication failure.
    Authentication,
    /// Authorization failure.
    Authorization,
    /// Downstream dependency failure.
    DependencyUnavailable,
    /// Internal infrastructure failure.
    Internal,
}

impl ErrorKind {
    /// Returns the stable structured-log value for this error kind.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Configuration => "configuration",
            Self::Transport => "transport",
            Self::Timeout => "timeout",
            Self::Authentication => "authentication",
            Self::Authorization => "authorization",
            Self::DependencyUnavailable => "dependency_unavailable",
            Self::Internal => "internal",
        }
    }
}

const _: fn(&ServerName, &BuildInfo) = self::log_service_starting;

const _: fn(&ObservabilityStartupSummary) = self::log_observability_startup_summary;

const _: fn(&ServerName, &AppName) = self::log_runtime_app_enabled;

const _: fn(&ServerName, &AppName, usize) = self::log_runtime_app_startup_order;

const _: fn(&ServerName, &TaskName) = self::log_runtime_startup_check_started;

const _: fn(&ServerName, &TaskName) = self::log_runtime_startup_check_completed;

const _: fn(&ServerName, &TaskName, TaskExecutionErrorKind) =
    self::log_runtime_startup_check_failed;

const _: fn(&ServerName, &TaskName) = self::log_runtime_critical_task_started;

const _: fn(&ServerName, &TaskName) = self::log_runtime_critical_task_ready;

type LogRuntimeCriticalTaskFailedSignature =
    fn(&ServerName, &TaskName, RuntimeCriticalTaskFailureStage, RuntimeCriticalTaskFailureReason);
const _: LogRuntimeCriticalTaskFailedSignature = self::log_runtime_critical_task_failed;

const _: fn(&ServerName, &AppName, &TaskName) = self::log_runtime_app_cleanup_started;

const _: fn(&ServerName, &AppName, &TaskName) = self::log_runtime_app_cleanup_completed;

type LogRuntimeAppCleanupFailedSignature =
    fn(&ServerName, &AppName, &TaskName, TaskExecutionErrorKind);
const _: LogRuntimeAppCleanupFailedSignature = self::log_runtime_app_cleanup_failed;

const _: fn(&ServerName) = self::log_no_runtime_apps_enabled;

const _: fn(&ServerName, BindAddress) = self::log_http_listener_started;

const _: fn(&ServerName, &TaskName, BindAddress) = self::log_grpc_listener_started;

const _: fn(&ServerName) = self::log_service_ready;

const _: fn(&ServerName, ServerRuntimePhase) = self::log_runtime_phase_transition;

const _: fn(&ServerName, ShutdownReason) = self::log_shutdown_requested;

const _: fn(&ServerName, ShutdownReason) = self::log_shutdown_completed;

type LogErrorSignature = fn(ErrorKind, &'static str, Option<RequestId>, Option<TraceId>);
const _: LogErrorSignature = self::log_error;
