// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.AppContractDescriptor. Do not edit.

/// Host-neutral descriptor for an app-owned contract crate.
///
/// App contracts are the stable boundary for DTOs, generated protobuf/Connect
/// types, route traits, and downstream-port traits. The descriptor is metadata
/// only; app-kit does not generate code, bind listeners, or implement RPCs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppContractDescriptor {
    name: AppContractName,
    proto_package: &'static str,
    services: &'static [AppContractService],
}
