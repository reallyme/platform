// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_descriptor_spec.proto. Do not edit.

/// Declarative app descriptor spec.
///
/// Apps should prefer this compact spec over hand-assembling descriptors. It
/// keeps app descriptors consistent while still requiring each app crate to
/// provide its own name and crate version explicitly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppDescriptorSpec {
    /// App name.
    pub app_name: &'static str,
    /// App crate version.
    pub app_version: &'static str,
    /// App metric namespace.
    pub metric_namespace: &'static str,
    /// App permission names.
    pub permissions: &'static [&'static str],
    /// App capability names.
    pub capabilities: &'static [&'static str],
    /// Host/transport adapter declarations.
    pub adapters: &'static [AppAdapterKind],
    /// Startup check names.
    pub startup_checks: &'static [&'static str],
    /// Background task names.
    pub background_tasks: &'static [&'static str],
    /// Cleanup hook names.
    pub cleanup_hooks: &'static [&'static str],
}

const _: fn(AppDescriptorSpec) -> Result<AppMetadata, AppKitError> = AppDescriptorSpec::metadata;

const _: fn(AppDescriptorSpec) -> Result<AppDescriptor, AppKitError> = AppDescriptorSpec::build;
