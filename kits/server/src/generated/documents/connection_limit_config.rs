// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Validated configuration derived from `RawConnectionLimits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectionLimitConfig {
    max_live: RuntimeConcurrencyLimit,
    max_per_source: RuntimeConcurrencyLimit,
}
