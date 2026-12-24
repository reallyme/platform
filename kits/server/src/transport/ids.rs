// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;

use thiserror::Error;
use uuid::Uuid;

include!("../generated/native/sdk_transport_ids.rs");

include!("../generated/documents/request_id.rs");

impl RequestId {
    /// Creates a fresh request identifier.
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    /// Wraps an already-validated UUID as a request identifier.
    pub fn from_uuid(value: Uuid) -> Self {
        Self(value)
    }

    /// Returns the raw UUID value.
    pub fn into_uuid(self) -> Uuid {
        self.0
    }

    /// Parses a request identifier from canonical UUID text.
    pub fn parse_str(value: &str) -> Result<Self, IdentifierValueError> {
        if !is_canonical_uuid(value) {
            return Err(IdentifierValueError::InvalidUuid);
        }
        let value = Uuid::parse_str(value).map_err(|_| IdentifierValueError::InvalidUuid)?;
        Ok(Self::from_uuid(value))
    }
}

impl fmt::Display for RequestId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

include!("../generated/documents/trace_id.rs");

impl TraceId {
    /// Creates a fresh trace identifier.
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    /// Wraps an already-validated UUID as a trace identifier.
    pub fn from_uuid(value: Uuid) -> Self {
        Self(value)
    }

    /// Returns the raw UUID value.
    pub fn into_uuid(self) -> Uuid {
        self.0
    }

    /// Parses a trace identifier from canonical UUID text.
    pub fn parse_str(value: &str) -> Result<Self, IdentifierValueError> {
        if !is_canonical_uuid(value) {
            return Err(IdentifierValueError::InvalidUuid);
        }
        let value = Uuid::parse_str(value).map_err(|_| IdentifierValueError::InvalidUuid)?;
        Ok(Self::from_uuid(value))
    }
}

fn is_canonical_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 36
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            8 | 13 | 18 | 23 => *byte == b'-',
            _ => byte.is_ascii_digit() || (b'a'..=b'f').contains(byte),
        })
}

impl fmt::Display for TraceId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[cfg(test)]
#[path = "ids_tests.rs"]
mod tests;
