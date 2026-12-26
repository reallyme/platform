// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_phase.proto. Do not edit.

/// Runtime phase watcher failures.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum ServerRuntimePhaseWatchError {
    /// The runtime phase publisher was dropped.
    #[error("server runtime phase publisher closed")]
    Closed,
    /// The transition subscriber lagged and missed one or more events.
    #[error("server runtime phase subscriber lagged")]
    Lagged {
        /// Number of skipped phase transition events.
        skipped: u64,
    },
}

const _: fn(ServerRuntimePhase) -> f64 = ServerRuntimePhase::metric_value;

impl ServerRuntimePhase {
    /// Returns the stable structured-log and metric label value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Initializing => "initializing",
            Self::BindingListeners => "binding_listeners",
            Self::StartingBackgroundTasks => "starting_background_tasks",
            Self::Serving => "serving",
            Self::Draining => "draining",
            Self::ShuttingDown => "shutting_down",
            Self::Stopped => "stopped",
            Self::Failed => "failed",
        }
    }
}

const _: fn(&ServerRuntimePhaseWatcher) -> ServerRuntimePhase = ServerRuntimePhaseWatcher::current;

const _: fn() -> (ServerRuntimePhaseReporter, ServerRuntimePhaseWatcher) =
    ServerRuntimePhaseReporter::new;

const _: fn(&ServerRuntimePhaseReporter) -> ServerRuntimePhaseWatcher =
    ServerRuntimePhaseReporter::subscribe;
