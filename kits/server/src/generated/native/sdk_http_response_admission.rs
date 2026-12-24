// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_response_admission.proto. Do not edit.

/// A guarded HTTP reply was rejected before the writer took ownership.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum HttpResponseWriteError {
    /// The request expired or its receiver has been closed.
    #[error("HTTP response admission is closed")]
    Closed,
    /// The selected response is not finite or violates the native response limits.
    #[error("invalid response for HTTP admission")]
    InvalidResponse,
}

type HttpResponseWriterAcceptSignature =
    fn(HttpResponseWriter, Response<Bytes>) -> Result<(), HttpResponseWriteError>;
const _: HttpResponseWriterAcceptSignature = HttpResponseWriter::accept;
