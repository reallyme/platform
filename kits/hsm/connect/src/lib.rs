// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Guarded Connect transport for the generated HSM signing service.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod service;
#[cfg(feature = "native-server")]
mod workload;

pub use service::{SigningGrant, register};

#[cfg(feature = "native-server")]
pub use workload::workload_signing_router;
