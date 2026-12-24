// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/example_sdk_custom_config.proto. Do not edit.

const _: fn(&ExampleCustomConfig) -> &str = ExampleCustomConfig::example_custom_property;

impl ExampleCustomConfig {
    /// Returns whether the hello use-case is enabled.
    pub const fn hello_enabled(&self) -> bool {
        self.hello_enabled
    }
}
