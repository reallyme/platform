// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.S3SignedMethod. Do not edit.

/// Validated native view of `S3SignedMethod`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum S3SignedMethod {
    /// Get.
    Get,
    /// Head.
    Head,
    /// Put if absent.
    PutIfAbsent,
    /// Delete.
    Delete,
}
