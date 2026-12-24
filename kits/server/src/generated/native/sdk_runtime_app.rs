// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_app.proto. Do not edit.

/// Validated name for a logical app hosted by a server runtime.
///
/// An app is a logical service unit inside one server process. App names flow
/// into startup diagnostics and composition validation, so they use the same
/// conservative DNS-label-style shape as server and task names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppName(String);

/// Validated HTTP mount point for an app router.
///
/// Mount paths are server-composition concerns rather than app behavior. The
/// root mount `/` merges the app router directly into the process router.
/// Non-root mounts are static absolute path prefixes such as `/api` or
/// `/internal-admin`; query strings, fragments, whitespace, and wildcard-like
/// patterns are rejected so route composition remains deterministic and
/// reviewable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppHttpMountPath(String);

/// Opaque handle to a runtime app for typed dependency declarations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeAppHandle {
    name: AppName,
}

/// Required dependency on another app hosted by the same runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeAppDependency {
    name: AppName,
}

const _: fn(&AppName) -> &str = AppName::as_str;

const _: fn() -> AppHttpMountPath = AppHttpMountPath::root;

const _: fn(&AppHttpMountPath) -> &str = AppHttpMountPath::as_str;

const _: fn(&RuntimeAppHandle) -> &AppName = RuntimeAppHandle::name;

const _: fn(&RuntimeAppHandle) -> RuntimeAppDependency = RuntimeAppDependency::from_handle;

const _: fn(AppName) -> RuntimeAppDependency = RuntimeAppDependency::from_app_name;

const _: fn(&RuntimeAppDependency) -> &AppName = RuntimeAppDependency::name;

const _: fn(AppName, Router) -> RuntimeApp = RuntimeApp::new;

const _: fn(&AppMetadata, Router) -> Result<RuntimeApp, StartupError> =
    RuntimeApp::from_app_metadata;

const _: fn(&RuntimeApp) -> &AppName = RuntimeApp::name;

const _: fn(&RuntimeApp) -> RuntimeAppHandle = RuntimeApp::handle;

const _: fn(RuntimeApp, AppHttpMountPath) -> RuntimeApp = RuntimeApp::with_http_mount;

const _: fn(RuntimeApp, AppCorsConfig) -> RuntimeApp = RuntimeApp::with_cors;

const _: fn(RuntimeApp, RuntimeAppDependency) -> RuntimeApp = RuntimeApp::with_dependency;

const _: fn(RuntimeApp, RuntimeStartupCheck) -> RuntimeApp = RuntimeApp::with_startup_check;

const _: fn(RuntimeApp, RuntimeBackgroundTask) -> RuntimeApp = RuntimeApp::with_background_task;

const _: fn(RuntimeApp, RuntimeCriticalTask) -> RuntimeApp = RuntimeApp::with_critical_task;

const _: fn(RuntimeApp, RuntimeCleanupHook) -> RuntimeApp = RuntimeApp::with_cleanup_hook;

#[cfg(feature = "mcp-oauth")]
const _: fn(RuntimeApp, crate::authn::mcp_oauth::McpOAuth) -> RuntimeApp =
    RuntimeApp::with_mcp_oauth;
