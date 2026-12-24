// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/example_sdk_behavior_config.proto. Do not edit.

/// Typed example app behavior config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExampleAppConfig {
    hello_enabled: bool,
}

const _: fn(bool) -> ExampleAppConfig = ExampleAppConfig::new;

impl ExampleAppConfig {
    /// Returns whether the hello use-case is enabled.
    pub const fn hello_enabled(self) -> bool {
        self.hello_enabled
    }
}
