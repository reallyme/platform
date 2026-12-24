// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_registration_descriptor.proto. Do not edit.

const _: fn(AppMetadata) -> AppRegistration = AppRegistration::new;

const _: fn(&AppRegistration) -> &AppMetadata = AppRegistration::metadata;

const _: fn(AppRegistration, AppDependency) -> AppRegistration = AppRegistration::with_dependency;

const _: fn(&AppRegistration) -> &[AppDependency] = AppRegistration::dependencies;
