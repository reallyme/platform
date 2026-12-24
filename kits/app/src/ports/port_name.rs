// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use crate::auth::validate_symbolic_name;
use crate::error::{AppKitError, AppKitField};

const MAX_PORT_NAME_BYTES: usize = 128;

include!("../generated/native/sdk_ports_port_name.rs");

impl AppPortName {
    /// Constructs a validated app port name.
    pub fn new(value: impl Into<String>) -> Result<Self, AppKitError> {
        let value = value.into();
        validate_symbolic_name(value.as_str(), AppKitField::PortName, MAX_PORT_NAME_BYTES)?;

        Ok(Self(value))
    }

    /// Returns the validated port name.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for AppPortName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("AppPortName").field(&self.0).finish()
    }
}

include!("../generated/native/app_port_name.rs");

#[cfg(test)]
#[path = "port_name_tests.rs"]
mod tests;
