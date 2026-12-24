// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.http.v1.HttpErrorBody. Do not edit.

/// Validated native view of `HttpErrorBody`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonErrorBody {
    code: ErrorCode,
    message: &'static str,
    request_id: Option<RequestId>,
    detail: Option<(String, Vec<u8>)>,
}

impl JsonErrorBody {
    fn wire_message(&self) -> wire::HttpErrorBody {
        wire::HttpErrorBody {
            code: self.code.wire_code().into(),
            message: self.message.to_owned(),
            request_id: self.request_id.map(|id| id.to_string()),
            details: self
                .detail
                .iter()
                .map(|(name, bytes)| wire::ErrorDetail {
                    r#type: name.clone(),
                    value: bytes.clone(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }
}

impl serde::Serialize for JsonErrorBody {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.wire_message(), serializer)
    }
}
