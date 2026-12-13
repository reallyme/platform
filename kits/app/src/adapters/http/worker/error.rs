// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;
use wasm_bindgen::JsValue;

/// Safe host-boundary failure reasons, independent of JavaScript exception text.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum WorkerHttpErrorReason {
    /// A request URL, method or header is invalid.
    #[error("invalid Worker HTTP request")]
    InvalidRequest,
    /// A response could not be constructed.
    #[error("invalid Worker HTTP response")]
    InvalidResponse,
    /// A stream returned malformed data or failed while reading.
    #[error("Worker HTTP body read failed")]
    BodyReadFailed,
    /// A stream exceeded the caller's byte budget.
    #[error("Worker HTTP body limit exceeded")]
    BodyTooLarge,
    /// A bounded allocation failed.
    #[error("Worker HTTP allocation failed")]
    AllocationFailed,
    /// A serialized response exceeded its budget or could not be encoded.
    #[error("Worker HTTP serialization failed")]
    SerializationFailed,
    /// The host could not execute the fetch operation.
    #[error("Worker HTTP fetch failed")]
    FetchFailed,
    /// The host exchange exceeded its deadline.
    #[error("Worker HTTP deadline exceeded")]
    Timeout,
}

/// Result returned by the Web HTTP adapter.
pub type Result<T> = std::result::Result<T, WorkerHttpErrorReason>;

impl From<WorkerHttpErrorReason> for JsValue {
    fn from(reason: WorkerHttpErrorReason) -> Self {
        // Only a finite host failure code crosses FFI; exception text and
        // arbitrary JavaScript values can contain credentials or request data.
        let code: u32 = match reason {
            WorkerHttpErrorReason::InvalidRequest => 1,
            WorkerHttpErrorReason::InvalidResponse => 2,
            WorkerHttpErrorReason::BodyReadFailed => 3,
            WorkerHttpErrorReason::BodyTooLarge => 4,
            WorkerHttpErrorReason::AllocationFailed => 5,
            WorkerHttpErrorReason::SerializationFailed => 6,
            WorkerHttpErrorReason::FetchFailed => 7,
            WorkerHttpErrorReason::Timeout => 8,
        };
        JsValue::from(code)
    }
}
