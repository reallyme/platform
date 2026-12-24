// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

include!("generated/documents/example_custom_config.rs");

include!("generated/native/sdk_custom_config.rs");

impl ExampleCustomConfig {
    /// Returns the example-only custom property.
    pub fn example_custom_property(&self) -> &str {
        self.example_custom_property.as_str()
    }
}
