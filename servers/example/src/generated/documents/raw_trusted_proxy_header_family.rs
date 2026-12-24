// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `RawTrustedProxyHeaderFamily`.
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum RawTrustedProxyHeaderFamily {
    /// forwarded.
    Forwarded,
    /// x forwarded.
    XForwarded,
}
