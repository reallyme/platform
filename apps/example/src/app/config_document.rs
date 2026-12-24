// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use reallyme_app_kit::{AppConfigDocumentError, AppConfigProfile};
pub use reallyme_example_contract::{
    ExampleAppConfigDocument, ExampleCustomConfig, parse_example_app_config_document,
};

reallyme_example_contract::bind_example_api!(example_app_config_document);

fn example_app_config_document_impl(
    profile: AppConfigProfile,
) -> Result<ExampleAppConfigDocument, AppConfigDocumentError> {
    parse_example_app_config_document(match profile {
        AppConfigProfile::Local => include_str!("../../config/local.jsonc"),
        AppConfigProfile::Staging => include_str!("../../config/staging.jsonc"),
        AppConfigProfile::Prod => include_str!("../../config/prod.jsonc"),
    })
}

#[cfg(test)]
#[path = "config_document_tests.rs"]
mod tests;
