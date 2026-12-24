// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `ServerRuntimePhase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ServerRuntimePhase {
    /// initializing.
    Initializing,
    /// binding listeners.
    BindingListeners,
    /// starting background tasks.
    StartingBackgroundTasks,
    /// serving.
    Serving,
    /// draining.
    Draining,
    /// shutting down.
    ShuttingDown,
    /// stopped.
    Stopped,
    /// failed.
    Failed,
}
