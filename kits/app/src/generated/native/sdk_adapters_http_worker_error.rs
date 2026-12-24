// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_http_worker_error.proto. Do not edit.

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
