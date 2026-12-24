// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_defaults.proto. Do not edit.

/// Default request body limit used by generic HTTP middleware if a service
/// chooses to adopt the server-kit baseline.
pub const DEFAULT_REQUEST_BODY_LIMIT_BYTES: usize = 1048576;

/// Default log format recommended by the server kit for deployed services.
pub const DEFAULT_LOG_FORMAT: LogFormat = LogFormat::Json;

/// Default request timeout used by generic HTTP middleware if a service chooses
/// to adopt the server-kit baseline.
pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Default metrics idle timeout used by the server-kit Prometheus recorder if
/// a service chooses to adopt the baseline configuration.
pub const DEFAULT_METRICS_IDLE_TIMEOUT: Duration = Duration::from_secs(30);

/// Default span-event behavior for tracing.
pub const DEFAULT_EMIT_SPAN_EVENTS: bool = false;
