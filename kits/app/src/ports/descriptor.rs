// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::AppPortName;

include!("../generated/native/sdk_ports_descriptor.rs");

impl AppPortDescriptor {
    /// Constructs a port descriptor.
    pub const fn new(name: AppPortName, required: bool) -> Self {
        Self { name, required }
    }

    /// Returns the port name.
    pub const fn name(&self) -> &AppPortName {
        &self.name
    }

    /// Returns whether the port is required for startup.
    pub const fn required(&self) -> bool {
        self.required
    }
}
