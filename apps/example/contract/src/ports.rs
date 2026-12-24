// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

include!("generated/native/sdk_ports.rs");

impl ExamplePorts {
    /// Constructs the empty example app port collection.
    pub const fn unconfigured() -> Self {
        Self { _ports: () }
    }
}
