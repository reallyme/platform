// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectVersioningPolicy. Do not edit.

/// API versioning posture for Connect services.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectVersioningPolicy {
    /// Versioning is encoded in protobuf package names, e.g. `reallyme.api.v1`.
    #[default]
    VersionedProtoPackages,
}
