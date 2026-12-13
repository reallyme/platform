// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Bounded, in-process HTTP testing through Tower's service interface.

mod body;
mod client;
mod error;
mod request;
mod response;

pub use client::TestServer;
pub use error::TestHttpErrorReason;
pub use request::TestRequest;
pub use response::TestResponse;

#[cfg(test)]
mod tests;
