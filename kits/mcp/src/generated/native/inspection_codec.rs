// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/mcp/v1/request_validation.proto. Do not edit.

// Borrow even explicit null tokens. Serde's usual Option decoding treats
// null as absent and would incorrectly accept null IDs as notifications.
fn present_token<'de, D: serde::Deserializer<'de>>(
    decoder: D,
) -> Result<Option<&'de RawValue>, D::Error> {
    serde::Deserialize::deserialize(decoder).map(Some)
}

fn string_value(value: &RawValue) -> Option<Zeroizing<String>> {
    serde_json::from_str(value.get()).ok().map(Zeroizing::new)
}

#[cfg(feature = "native")]
pub(crate) fn request_id(value: &RawValue) -> Option<rmcp::model::RequestId> {
    serde_json::from_str(value.get()).ok()
}

#[derive(serde::Deserialize)]
struct RpcEnvelope<'a> {
    #[serde(
        borrow,
        default,
        rename = "jsonrpc",
        deserialize_with = "present_token"
    )]
    jsonrpc: Option<&'a RawValue>,
    #[serde(borrow, default, rename = "id", deserialize_with = "present_token")]
    id: Option<&'a RawValue>,
    #[serde(borrow, default, rename = "method", deserialize_with = "present_token")]
    method: Option<&'a RawValue>,
    #[serde(borrow, default, rename = "params", deserialize_with = "present_token")]
    params: Option<&'a RawValue>,
    #[serde(borrow, default, rename = "result", deserialize_with = "present_token")]
    result: Option<&'a RawValue>,
    #[serde(borrow, default, rename = "error", deserialize_with = "present_token")]
    error: Option<&'a RawValue>,
}
impl<'a> RpcEnvelope<'a> {
    fn read(json: &'a [u8]) -> Result<Self, InspectionError> {
        serde_json::from_slice(json).map_err(|_| InspectionError::InvalidEnvelope)
    }
}
#[derive(serde::Deserialize)]
struct ToolParameters<'a> {
    #[serde(borrow, default, rename = "name", deserialize_with = "present_token")]
    name: Option<&'a RawValue>,
    #[serde(
        borrow,
        default,
        rename = "arguments",
        deserialize_with = "present_token"
    )]
    arguments: Option<&'a RawValue>,
}
impl<'a> ToolParameters<'a> {
    fn read(json: &'a [u8]) -> Result<Self, InspectionError> {
        serde_json::from_slice(json).map_err(|_| InspectionError::InvalidEnvelope)
    }
}
#[derive(serde::Deserialize)]
struct InitializeParameters<'a> {
    #[serde(
        borrow,
        default,
        rename = "protocolVersion",
        deserialize_with = "present_token"
    )]
    protocol_version: Option<&'a RawValue>,
}
impl<'a> InitializeParameters<'a> {
    fn read(json: &'a [u8]) -> Result<Self, InspectionError> {
        serde_json::from_slice(json).map_err(|_| InspectionError::InvalidEnvelope)
    }
}
