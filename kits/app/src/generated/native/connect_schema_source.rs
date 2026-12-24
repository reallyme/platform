// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectSchemaSource. Do not edit.

/// Canonical schema source for Connect/gRPC/HTTP adapter contracts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectSchemaSource {
    /// Buf-managed protobuf contracts are canonical.
    #[default]
    BufProtobuf,
}
