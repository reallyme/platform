// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_lifecycle_cleanup.proto. Do not edit.

/// Future returned by an app cleanup hook.
pub type AppCleanupFuture<'a> =
    Pin<Box<dyn Future<Output = Result<(), AppLifecycleError>> + Send + 'a>>;

/// Host-neutral app cleanup hook.
///
/// Hosts run cleanup during shutdown according to host-specific ordering and
/// timeout policy. Hooks are for app-owned resources only.
pub trait AppCleanupHook: Send + Sync {
    /// Returns the stable cleanup hook name.
    fn name(&self) -> &AppLifecycleName;
    /// Runs app cleanup.
    fn cleanup(&self) -> AppCleanupFuture<'_>;
}
