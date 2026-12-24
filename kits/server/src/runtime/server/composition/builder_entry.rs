// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Entry point for constructing a validated server runtime.

use super::{ServerRuntime, ServerRuntimeBuilder};

include!("../../../generated/native/sdk_runtime_server_composition_builder_entry.rs");

impl ServerRuntime {
    /// Creates a new server runtime builder.
    pub fn builder() -> ServerRuntimeBuilder {
        ServerRuntimeBuilder::default()
    }
}
