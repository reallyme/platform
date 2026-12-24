// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#[cfg(feature = "testing")]
use reallyme_example_contract::{ExampleAppConfig, ExamplePorts};
pub use reallyme_example_contract::{
    ExampleAppContext, ExampleAppCore, ExampleAppState, context_from_config_document, new_context,
};

#[cfg(feature = "testing")]
reallyme_example_contract::bind_example_api!(for_tests_only_local_context);

#[cfg(feature = "testing")]
fn for_tests_only_local_context_impl() -> ExampleAppContext {
    new_context(ExampleAppConfig::new(true), ExamplePorts::unconfigured())
}
