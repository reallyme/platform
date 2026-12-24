// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_lifecycle_descriptor.proto. Do not edit.

const _: fn(AppLifecycleName) -> AppStartupCheckDescriptor = AppStartupCheckDescriptor::new;

const _: fn(&AppStartupCheckDescriptor) -> &AppLifecycleName = AppStartupCheckDescriptor::name;

const _: fn(AppLifecycleName) -> AppBackgroundTaskDescriptor = AppBackgroundTaskDescriptor::new;

const _: fn(&AppBackgroundTaskDescriptor) -> &AppLifecycleName = AppBackgroundTaskDescriptor::name;

const _: fn(AppLifecycleName) -> AppCleanupHookDescriptor = AppCleanupHookDescriptor::new;

const _: fn(&AppCleanupHookDescriptor) -> &AppLifecycleName = AppCleanupHookDescriptor::name;
