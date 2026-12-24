// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_lifecycle_startup.proto. Do not edit.

/// Future returned by an app startup check.
pub type AppStartupCheckFuture<'a> =
    Pin<Box<dyn Future<Output = Result<(), AppLifecycleError>> + Send + 'a>>;

/// Host-neutral app startup check.
///
/// Hosts run startup checks before marking their app or process ready. Checks
/// should validate app-owned dependencies and configuration, not bind listeners
/// or perform host lifecycle work.
pub trait AppStartupCheck: Send + Sync {
    /// Returns the stable startup-check name.
    fn name(&self) -> &AppLifecycleName;
    /// Runs the startup check.
    fn run(&self) -> AppStartupCheckFuture<'_>;
}
