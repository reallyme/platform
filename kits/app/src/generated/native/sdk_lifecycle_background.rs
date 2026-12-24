// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_lifecycle_background.proto. Do not edit.

/// Future returned by an app background task.
pub type AppBackgroundTaskFuture<'a> =
    Pin<Box<dyn Future<Output = Result<(), AppLifecycleError>> + Send + 'a>>;

/// Host-neutral app background task contract.
///
/// The host owns task supervision and cancellation. Apps provide bounded,
/// cancellation-aware work through this trait.
pub trait AppBackgroundTask: Send + Sync {
    /// Returns the stable task name.
    fn name(&self) -> &AppLifecycleName;
    /// Runs the background task using a host-provided shutdown observer.
    fn run<'a>(&'a self, shutdown: &'a dyn AppTaskShutdown) -> AppBackgroundTaskFuture<'a>;
}
