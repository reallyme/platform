// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `RawConnectionLimits`.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConnectionLimits {
    /// Document member `max_live`.
    max_live: usize,
    /// Document member `max_per_source`.
    max_per_source: usize,
}
