// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::AppPortDescriptor;

include!("../generated/native/sdk_ports_downstream.rs");

impl AppDownstreamPortDescriptor {
    /// Constructs a downstream descriptor from a generic port descriptor.
    pub const fn new(port: AppPortDescriptor) -> Self {
        Self { port }
    }

    /// Returns the underlying port descriptor.
    pub const fn port(&self) -> &AppPortDescriptor {
        &self.port
    }
}
