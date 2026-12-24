// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

pub use reallyme_example_contract::{
    EXAMPLE_APP_NAME, EXAMPLE_BACKGROUND_TASK_NAME, EXAMPLE_CLEANUP_HOOK_NAME,
    EXAMPLE_STARTUP_CHECK_NAME, example_app_descriptor, example_app_metadata,
};

#[cfg(test)]
#[path = "descriptor_tests.rs"]
mod tests;
