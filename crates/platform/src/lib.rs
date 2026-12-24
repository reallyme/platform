// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The public entry point for ReallyMe Platform.
//!
//! Platform separates host-neutral application behavior from the native or
//! edge host that executes it. The facade always exposes the application
//! contracts in [`app`]. The native runtime and infrastructure integrations are
//! available through explicit features so applications pay only for the
//! capabilities they select.
//!
//! Individual Platform crates remain independently usable. This facade keeps
//! their types identical by re-exporting the crates rather than wrapping them.

#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used))]

#[path = "generated/native/sdk_facade.rs"]
mod kits;

pub use kits::app;
#[cfg(feature = "foundationdb")]
pub use kits::foundationdb;
#[cfg(feature = "hsm")]
pub use kits::hsm;
#[cfg(feature = "nats")]
pub use kits::nats;
#[cfg(feature = "postgres")]
pub use kits::postgres;
#[cfg(feature = "s3")]
pub use kits::s3;
#[cfg(feature = "native-server")]
pub use kits::server;
#[cfg(feature = "typesense")]
pub use kits::typesense;
#[cfg(feature = "valkey")]
pub use kits::valkey;
