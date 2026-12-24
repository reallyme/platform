// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.app.v1.AppDescriptor. Do not edit.

/// Host-neutral descriptor for a ReallyMe app.
///
/// This descriptor is the standard app-kit summary of what an app is and what
/// it exposes. It intentionally does not contain host runtime objects such as
/// Axum routers, tonic services, listener sockets, shutdown tokens, or task
/// handles.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(
    into = "crate::app_contract::AppDescriptor",
    try_from = "crate::app_contract::AppDescriptor"
)]
pub struct AppDescriptor {
    metadata: AppMetadata,
    config_source: Option<AppConfigSource>,
    metric_namespace: AppMetricNamespace,
    dependencies: Vec<AppDependency>,
    permissions: Vec<AppPermission>,
    capabilities: Vec<AppCapability>,
    adapters: Vec<AppAdapterKind>,
    startup_checks: Vec<AppStartupCheckDescriptor>,
    background_tasks: Vec<AppBackgroundTaskDescriptor>,
    cleanup_hooks: Vec<AppCleanupHookDescriptor>,
}
