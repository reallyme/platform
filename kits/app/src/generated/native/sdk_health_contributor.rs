// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_health_contributor.proto. Do not edit.

/// Future returned by an app health contributor.
pub type AppHealthFuture<'a> =
    Pin<Box<dyn Future<Output = Result<AppHealthContribution, AppLifecycleError>> + Send + 'a>>;

/// Host-neutral app health contributor.
pub trait AppHealthContributor: Send + Sync {
    /// Returns this app's health contribution.
    fn app_health(&self) -> AppHealthFuture<'_>;
}
