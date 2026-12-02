// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{Result, WorkerHttpErrorReason};

/// A Web Headers handle; values are never included in adapter errors or Debug output.
pub struct Headers(pub(super) web_sys::Headers);

impl Headers {
    /// Creates an empty header collection.
    pub fn new() -> Result<Self> {
        web_sys::Headers::new()
            .map(Self)
            .map_err(|_| WorkerHttpErrorReason::InvalidRequest)
    }

    /// Reads one header using the host's standard duplicate-field handling.
    pub fn get(&self, name: &str) -> Result<Option<String>> {
        self.0
            .get(name)
            .map_err(|_| WorkerHttpErrorReason::InvalidRequest)
    }

    /// Sets a header, rejecting invalid names or values.
    pub fn set(&self, name: &str, value: &str) -> Result<()> {
        if name.len() > 128 || value.len() > 32_768 {
            return Err(WorkerHttpErrorReason::InvalidRequest);
        }
        self.0
            .set(name, value)
            .map_err(|_| WorkerHttpErrorReason::InvalidRequest)
    }

    /// Transfers the checked collection into a Web RequestInit dictionary.
    pub fn into_web(self) -> web_sys::Headers {
        self.0
    }
}
