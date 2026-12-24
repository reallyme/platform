// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectRuntimeIntegrationPolicy. Do not edit.

/// Runtime integration posture for Connect adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectRuntimeIntegrationPolicy {
    /// App adapters return Tower-native Connect routers/services.
    #[default]
    TowerNativeRouter,
}
