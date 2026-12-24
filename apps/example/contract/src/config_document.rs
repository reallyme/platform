// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::ExampleCustomConfig;
use reallyme_app_kit::{
    AppConfigDocumentError, AppJsoncConfigDocument, parse_app_jsonc_config_document,
};

include!("generated/native/sdk_config_document.rs");

/// Parses and validates an example app JSONC config document.
pub fn parse_example_app_config_document(
    value: &str,
) -> Result<ExampleAppConfigDocument, AppConfigDocumentError> {
    parse_app_jsonc_config_document(value)
}
