// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Bind a workload to an approved HSM key and keep signing input semantics
//! independent of the provider and the format that consumes the signature.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(feature = "connect")]
pub mod connect;
mod signing;

pub use signing::{
    Algorithm, Error, ErrorReason, Input, Key, MAX_MESSAGE_BYTES, Signature, Signer, Signing,
};
