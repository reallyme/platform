// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

/// Typed projection of `AppDependencyBindingKey`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppDependencyBindingKey {
    /// Document member `source_app`.
    source_app: AppName,
    /// Document member `port_name`.
    port_name: AppPortName,
}
