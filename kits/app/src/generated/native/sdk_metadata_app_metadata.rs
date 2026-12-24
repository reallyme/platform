// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_metadata_app_metadata.proto. Do not edit.

const _: fn(AppName, AppVersion) -> AppMetadata = AppMetadata::new;

const _: fn(&AppMetadata) -> &AppName = AppMetadata::name;

const _: fn(&AppMetadata) -> &AppVersion = AppMetadata::version;
