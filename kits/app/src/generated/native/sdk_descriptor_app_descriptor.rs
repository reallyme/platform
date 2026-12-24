// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_descriptor_app_descriptor.proto. Do not edit.

const _: fn(AppMetadata, AppMetricNamespace) -> AppDescriptor = AppDescriptor::new;

const _: fn(&AppDescriptor) -> &AppMetadata = AppDescriptor::metadata;

const _: fn(&AppDescriptor) -> Option<&AppConfigSource> = AppDescriptor::config_source;

const _: fn(&AppDescriptor) -> &AppMetricNamespace = AppDescriptor::metric_namespace;

const _: fn(&AppDescriptor) -> &[AppDependency] = AppDescriptor::dependencies;

const _: fn(&AppDescriptor) -> &[AppPermission] = AppDescriptor::permissions;

const _: fn(&AppDescriptor) -> &[AppCapability] = AppDescriptor::capabilities;

const _: fn(&AppDescriptor) -> &[AppAdapterKind] = AppDescriptor::adapters;

const _: fn(&AppDescriptor) -> &[AppStartupCheckDescriptor] = AppDescriptor::startup_checks;

const _: fn(&AppDescriptor) -> &[AppBackgroundTaskDescriptor] = AppDescriptor::background_tasks;

const _: fn(&AppDescriptor) -> &[AppCleanupHookDescriptor] = AppDescriptor::cleanup_hooks;

const _: fn(AppDescriptor, AppConfigSource) -> AppDescriptor = AppDescriptor::with_config_source;

const _: fn(AppDescriptor, AppDependency) -> AppDescriptor = AppDescriptor::with_dependency;

const _: fn(AppDescriptor, AppPermission) -> AppDescriptor = AppDescriptor::with_permission;

const _: fn(AppDescriptor, AppCapability) -> AppDescriptor = AppDescriptor::with_capability;

const _: fn(AppDescriptor, AppAdapterKind) -> AppDescriptor = AppDescriptor::with_adapter;

const _: fn(AppDescriptor, AppStartupCheckDescriptor) -> AppDescriptor =
    AppDescriptor::with_startup_check;

const _: fn(AppDescriptor, AppBackgroundTaskDescriptor) -> AppDescriptor =
    AppDescriptor::with_background_task;

const _: fn(AppDescriptor, AppCleanupHookDescriptor) -> AppDescriptor =
    AppDescriptor::with_cleanup_hook;
