// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use reallyme_app_kit::{
    AppAdapterKind, AppDescriptor, AppDescriptorSpec, AppKitError, AppMetadata,
};

include!("generated/native/sdk_descriptor.rs");

const EXAMPLE_APP_DESCRIPTOR_SPEC: AppDescriptorSpec = AppDescriptorSpec {
    app_name: EXAMPLE_APP_NAME,
    app_version: env!("CARGO_PKG_VERSION"),
    metric_namespace: "reallyme_example",
    permissions: &["reallyme-example.hello"],
    capabilities: &["connect_rpc", "http", "server", "worker"],
    adapters: &[
        AppAdapterKind::ConnectRpc,
        AppAdapterKind::Http,
        AppAdapterKind::Server,
        AppAdapterKind::Worker,
    ],
    startup_checks: &[EXAMPLE_STARTUP_CHECK_NAME],
    background_tasks: &[EXAMPLE_BACKGROUND_TASK_NAME],
    cleanup_hooks: &[EXAMPLE_CLEANUP_HOOK_NAME],
};

/// Returns host-neutral example app metadata.
pub fn example_app_metadata() -> Result<AppMetadata, AppKitError> {
    EXAMPLE_APP_DESCRIPTOR_SPEC.metadata()
}

/// Returns the host-neutral example app descriptor.
pub fn example_app_descriptor() -> Result<AppDescriptor, AppKitError> {
    EXAMPLE_APP_DESCRIPTOR_SPEC.build()
}
