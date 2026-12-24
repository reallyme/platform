// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectErrorMappingPolicy. Do not edit.

/// Public error mapping posture for Connect adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectErrorMappingPolicy {
    /// App/internal errors must pass through typed public RPC error mapping.
    #[default]
    TypedPublicContractOnly,
}
