// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_http_worker_response.proto. Do not edit.

/// A Web response whose construction failures have already been classified.
pub struct Response(pub(super) web_sys::Response);

impl Response {
    /// Encodes a bounded ProtoJSON/serde value with status 200.
    pub fn from_json(value: &impl serde::Serialize) -> Result<Self> {
        Self::json_with_status(value, 200)
    }

    /// Encodes a JSON response without retaining plaintext in freed growth buffers.
    pub fn json_with_status(value: &impl serde::Serialize, status: u16) -> Result<Self> {
        let mut writer = JsonBody {
            bytes: Zeroizing::new(Vec::new()),
        };
        writer
            .bytes
            .try_reserve_exact(MAX_JSON_RESPONSE_BYTES)
            .map_err(|_| WorkerHttpErrorReason::AllocationFailed)?;
        serde_json::to_writer(&mut writer, value)
            .map_err(|_| WorkerHttpErrorReason::SerializationFailed)?;
        ResponseBuilder::new()?
            .with_header("content-type", "application/json")?
            .with_status(status)
            .fixed_sensitive(writer.bytes)
    }
}
