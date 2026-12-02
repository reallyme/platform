// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Typed Web-standard HTTP adaptation for WebAssembly hosts.

mod body;
mod deadline;
mod error;
mod fetch;
mod headers;
mod request;
mod response;

#[cfg(test)]
mod tests;

pub use error::{Result, WorkerHttpErrorReason};
pub use fetch::{FetchResponse, fetch};
pub use headers::Headers;
pub use request::{Method, Request};
pub use response::{Response, ResponseBuilder};
