// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.ConnectJsonCompatibilityPolicy. Do not edit.

/// JSON compatibility posture for Connect-enabled apps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectJsonCompatibilityPolicy {
    /// JSON is a reviewed compatibility/debug surface, not the default client path.
    #[default]
    CompatibilityOnlyByException,
}
