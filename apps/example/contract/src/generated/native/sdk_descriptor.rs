// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/example_sdk_descriptor.proto. Do not edit.

const _: fn() -> Result<AppMetadata, AppKitError> = self::example_app_metadata;

const _: fn() -> Result<AppDescriptor, AppKitError> = self::example_app_descriptor;

/// Stable app name used by host compositions.
pub const EXAMPLE_APP_NAME: &str = "example-app";

/// Stable lifecycle name for the example app's startup readiness gate.
pub const EXAMPLE_STARTUP_CHECK_NAME: &str = "startup-check";

/// Stable lifecycle name for the example app's background task.
pub const EXAMPLE_BACKGROUND_TASK_NAME: &str = "background-task";

/// Stable lifecycle name for the example app's cleanup hook.
pub const EXAMPLE_CLEANUP_HOOK_NAME: &str = "cleanup-hook";
