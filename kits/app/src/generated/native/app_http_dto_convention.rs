// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.AppHttpDtoConvention. Do not edit.

/// Standard posture for HTTP DTOs derived from app contracts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppHttpDtoConvention {
    /// HTTP DTOs are compatibility/adaptation DTOs mapped from canonical
    /// proto-shaped requests/responses.
    CompatibilityAdapter,
}
