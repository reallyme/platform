// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use reallyme_app_kit::{StandardAppContext, StandardAppCore, StandardAppState};

use crate::ExamplePorts;

use super::{ExampleAppConfig, ExampleAppConfigDocument};

include!("generated/native/sdk_context.rs");

/// Constructs app context from validated app config and typed ports.
pub fn new_context(config: ExampleAppConfig, ports: ExamplePorts) -> ExampleAppContext {
    ExampleAppContext::new(ExampleAppCore::new(ExampleAppState::new(config)), ports)
}

/// Constructs context from a validated standard app JSONC config document.
pub fn context_from_config_document(
    document: &ExampleAppConfigDocument,
    ports: ExamplePorts,
) -> ExampleAppContext {
    new_context(
        ExampleAppConfig::new(document.custom().hello_enabled()),
        ports,
    )
}
