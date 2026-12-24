// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Generated protobuf/Connect code boundary.
//!
//! This crate is the long-term home for generated code emitted by `buf
//! generate`. App adapters import generated transport code from this contract
//! crate so DTOs and RPC service traits have one canonical owner.

/// Canonical protobuf package for the example app.
pub use rpc::EXAMPLE_PROTO_PACKAGE;

/// Generated RPC identity constants available without transport features.
#[path = "generated/rpc.rs"]
pub mod rpc;

/// Generated Connect service stubs for the example app.
#[allow(missing_docs)]
#[cfg(feature = "connect")]
#[path = "generated/connect/mod.rs"]
pub mod connect;

/// Generated Buffa protobuf message and view types for the example app.
#[allow(missing_docs)]
#[path = "generated/buffa/mod.rs"]
pub mod proto;

// The host types referenced by these signatures resolve in the implementing app.
include!("generated/native/sdk_app_bindings.rs");
