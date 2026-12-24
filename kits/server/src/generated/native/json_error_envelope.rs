// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.http.v1.HttpErrorEnvelope. Do not edit.

/// Validated native view of `HttpErrorEnvelope`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonErrorEnvelope {
    error: JsonErrorBody,
}

impl JsonErrorEnvelope {
    fn wire_message(&self) -> wire::HttpErrorEnvelope {
        wire::HttpErrorEnvelope {
            error: self.error.wire_message().into(),
            ..Default::default()
        }
    }
}

impl serde::Serialize for JsonErrorEnvelope {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.wire_message(), serializer)
    }
}
