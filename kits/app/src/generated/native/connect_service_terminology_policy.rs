// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectServiceTerminologyPolicy. Do not edit.

/// Terminology boundary between protobuf and ReallyMe runtime architecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectServiceTerminologyPolicy {
    /// A protobuf `service` is an app-owned RPC trait/surface, not a server process.
    #[default]
    ProtoServiceIsAppOwnedRpcSurface,
}
