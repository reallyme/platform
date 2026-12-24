// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_observability_tracing.proto. Do not edit.

/// Supported tracing output modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TracingOutputMode {
    /// Structured JSON logs intended for production ingestion.
    Json,
    /// Compact human-readable logs intended for local development.
    Pretty,
}

type InitTracingSignature = fn(ServerName, &ObservabilityConfig) -> Result<(), ObservabilityError>;
const _: InitTracingSignature = self::init_tracing;

type InitJsonTracingSignature = fn(EnvFilter, FmtSpan) -> Result<(), ObservabilityError>;
const _: InitJsonTracingSignature = self::init_json_tracing;

type InitPrettyTracingSignature = fn(EnvFilter, FmtSpan) -> Result<(), ObservabilityError>;
const _: InitPrettyTracingSignature = self::init_pretty_tracing;
