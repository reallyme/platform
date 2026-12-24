// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectFrameworkPolicy. Do not edit.

/// Framework coupling posture for app-owned Connect handlers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectFrameworkPolicy {
    /// Connect handlers should remain independent of Axum/Hyper listener ownership.
    #[default]
    FrameworkAgnosticHandlers,
}
