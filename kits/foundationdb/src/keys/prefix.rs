// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Typed key prefixes.

use crate::keys::{error::KeyLabelError, validation::validate_static_key_label};

include!("../generated/native/sdk_keys_prefix.rs");

impl KeyPrefix {
    /// Creates a prefix from a compile-time allowlisted value.
    pub fn from_static(value: &'static str) -> Result<Self, KeyLabelError> {
        validate_static_key_label(value)?;
        Ok(Self { value })
    }

    /// Returns the textual prefix label.
    pub const fn as_str(self) -> &'static str {
        self.value
    }
}
