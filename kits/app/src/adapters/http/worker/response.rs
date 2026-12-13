// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{Headers, Result, WorkerHttpErrorReason, body};
use serde::Serialize;
use std::io::{Error, ErrorKind, Write};
use zeroize::Zeroizing;

const MAX_JSON_RESPONSE_BYTES: usize = 64 * 1024;

/// A Web response whose construction failures have already been classified.
pub struct Response(pub(super) web_sys::Response);

impl Response {
    /// Encodes a bounded ProtoJSON/serde value with status 200.
    pub fn from_json(value: &impl Serialize) -> Result<Self> {
        Self::json_with_status(value, 200)
    }

    /// Encodes a JSON response without retaining plaintext in freed growth buffers.
    pub fn json_with_status(value: &impl Serialize, status: u16) -> Result<Self> {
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

    /// Returns a borrowed handle to response headers.
    pub fn headers(&self) -> Headers {
        Headers(self.0.headers())
    }

    /// Returns a mutable host header handle.
    pub fn headers_mut(&mut self) -> Headers {
        self.headers()
    }

    /// Returns the HTTP status.
    pub fn status_code(&self) -> u16 {
        self.0.status()
    }

    /// Reads the response within the caller's byte budget.
    pub async fn bytes(&mut self, maximum: usize) -> Result<Zeroizing<Vec<u8>>> {
        if self.0.body_used() {
            return Err(WorkerHttpErrorReason::BodyReadFailed);
        }
        body::read_bounded(self.0.body(), maximum).await
    }

    /// Transfers the response to the JavaScript host without another body copy.
    pub fn into_web(self) -> web_sys::Response {
        self.0
    }
}

/// Builds only the HTTP response facilities required by the host adapter.
pub struct ResponseBuilder {
    headers: Headers,
    status: u16,
}

impl ResponseBuilder {
    /// Starts a status-200 response with empty headers.
    pub fn new() -> Result<Self> {
        Ok(Self {
            headers: Headers::new()?,
            status: 200,
        })
    }

    /// Adds a checked response header.
    pub fn with_header(self, name: &str, value: &str) -> Result<Self> {
        self.headers.set(name, value)?;
        Ok(self)
    }

    /// Selects the status; the final constructor validates the permitted Web range.
    pub fn with_status(mut self, status: u16) -> Self {
        self.status = status;
        self
    }

    /// Builds an empty response, including statuses that forbid a body.
    pub fn empty(self) -> Result<Response> {
        self.finish(None)
    }

    /// Transfers an encoded body into a cleanup-owned buffer during host construction.
    pub fn fixed(self, bytes: Vec<u8>) -> Result<Response> {
        self.fixed_sensitive(Zeroizing::new(bytes))
    }

    fn fixed_sensitive(self, mut bytes: Zeroizing<Vec<u8>>) -> Result<Response> {
        self.finish(Some(bytes.as_mut_slice()))
    }

    fn finish(self, bytes: Option<&mut [u8]>) -> Result<Response> {
        if !(200..=599).contains(&self.status) {
            return Err(WorkerHttpErrorReason::InvalidResponse);
        }
        let init = web_sys::ResponseInit::new();
        init.set_status(self.status);
        init.set_headers(&self.headers.0);
        web_sys::Response::new_with_opt_u8_array_and_init(bytes, &init)
            .map(Response)
            .map_err(|_| WorkerHttpErrorReason::InvalidResponse)
    }
}

struct JsonBody {
    bytes: Zeroizing<Vec<u8>>,
}

impl Write for JsonBody {
    fn write(&mut self, value: &[u8]) -> std::io::Result<usize> {
        let next = self
            .bytes
            .len()
            .checked_add(value.len())
            .filter(|length| *length <= MAX_JSON_RESPONSE_BYTES)
            .ok_or_else(|| Error::from(ErrorKind::FileTooLarge))?;
        let _bounded_length = next;
        self.bytes.extend_from_slice(value);
        Ok(value.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
