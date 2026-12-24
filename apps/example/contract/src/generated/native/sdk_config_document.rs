// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/example_sdk_config_document.proto. Do not edit.

/// Standard example app JSONC config document.
pub type ExampleAppConfigDocument = AppJsoncConfigDocument<ExampleCustomConfig>;

const _: fn(&str) -> Result<ExampleAppConfigDocument, AppConfigDocumentError> =
    self::parse_example_app_config_document;
