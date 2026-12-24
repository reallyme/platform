// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;
use tokio::sync::{broadcast, watch};

include!("../generated/documents/server_runtime_phase.rs");

include!("../generated/native/sdk_runtime_phase.rs");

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

    /// Returns a stable numeric value for gauge-style metrics.
    pub const fn metric_value(self) -> f64 {
        match self {
            Self::Initializing => 0.0,
            Self::BindingListeners => 1.0,
            Self::StartingBackgroundTasks => 2.0,
            Self::Serving => 3.0,
            Self::Draining => 4.0,
            Self::ShuttingDown => 5.0,
            Self::Stopped => 6.0,
            Self::Failed => 7.0,
        }
    }
}

/// Read-only runtime lifecycle phase subscription.
///
/// The watcher exposes the current phase through a watch channel and ordered
/// transition events through a bounded broadcast channel. App crates can
/// observe phases for tests or background coordination, but cannot mutate
/// runtime phase state.
pub struct ServerRuntimePhaseWatcher {
    current: watch::Receiver<ServerRuntimePhase>,
    transitions: broadcast::Receiver<ServerRuntimePhase>,
}

impl ServerRuntimePhaseWatcher {
    /// Returns the latest observed runtime phase.
    pub fn current(&self) -> ServerRuntimePhase {
        *self.current.borrow()
    }

    /// Waits until the current runtime phase changes and returns the new value.
    pub async fn changed(&mut self) -> Result<ServerRuntimePhase, ServerRuntimePhaseWatchError> {
        self.current
            .changed()
            .await
            .map_err(|_| ServerRuntimePhaseWatchError::Closed)?;
        Ok(self.current())
    }

    /// Waits for the next ordered phase transition event.
    pub async fn next_transition(
        &mut self,
    ) -> Result<ServerRuntimePhase, ServerRuntimePhaseWatchError> {
        self.transitions.recv().await.map_err(|error| match error {
            broadcast::error::RecvError::Closed => ServerRuntimePhaseWatchError::Closed,
            broadcast::error::RecvError::Lagged(skipped) => {
                ServerRuntimePhaseWatchError::Lagged { skipped }
            }
        })
    }
}

/// Emits runtime lifecycle phase transitions.
///
/// The reporter is cloneable so it can be passed through runtime construction,
/// but only `reallyme-server-kit` should publish transitions. App crates
/// subscribe to the returned receiver to observe lifecycle changes without
/// mutating runtime state themselves.
#[derive(Debug, Clone)]
pub struct ServerRuntimePhaseReporter {
    current_sender: watch::Sender<ServerRuntimePhase>,
    transition_sender: broadcast::Sender<ServerRuntimePhase>,
}

impl Default for ServerRuntimePhaseReporter {
    fn default() -> Self {
        Self::new().0
    }
}

impl ServerRuntimePhaseReporter {
    /// Creates a new phase reporter and watch receiver.
    pub fn new() -> (Self, ServerRuntimePhaseWatcher) {
        let (current_sender, current_receiver) = watch::channel(ServerRuntimePhase::Initializing);
        let (transition_sender, transition_receiver) = broadcast::channel(32);
        (
            Self {
                current_sender,
                transition_sender,
            },
            ServerRuntimePhaseWatcher {
                current: current_receiver,
                transitions: transition_receiver,
            },
        )
    }

    /// Returns a new receiver subscribed to this reporter.
    pub fn subscribe(&self) -> ServerRuntimePhaseWatcher {
        ServerRuntimePhaseWatcher {
            current: self.current_sender.subscribe(),
            transitions: self.transition_sender.subscribe(),
        }
    }

    pub(crate) fn transition(&self, phase: ServerRuntimePhase) {
        let _ = self.current_sender.send(phase);
        let _ = self.transition_sender.send(phase);
    }
}

#[cfg(test)]
#[path = "phase_tests.rs"]
mod tests;
