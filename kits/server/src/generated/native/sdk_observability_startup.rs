// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_observability_startup.proto. Do not edit.

/// Safe startup summary for observability configuration.
///
/// This wrapper exists so services can emit one stable startup summary object
/// without reassembling observability fields ad hoc in each binary. The summary
/// intentionally includes only non-secret operational configuration. The raw
/// tracing filter is deliberately summarized as "configured" rather than
/// exposed because it originates from deployment configuration and may contain
/// arbitrary operator-provided module paths or directives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservabilityStartupSummary {
    server_name: String,
    deployment_region: DeploymentRegion,
    log_format: LogFormat,
    emit_span_events: bool,
    tracing_filter_configured: bool,
    metrics_idle_timeout: MetricsIdleTimeout,
}

const _: fn(&ObservabilityStartupSummary) -> &str = ObservabilityStartupSummary::server_name;

const _: fn(&ObservabilityStartupSummary) -> &DeploymentRegion =
    ObservabilityStartupSummary::deployment_region;

const _: fn(&ObservabilityStartupSummary) -> LogFormat = ObservabilityStartupSummary::log_format;

const _: fn(&ObservabilityStartupSummary) -> bool = ObservabilityStartupSummary::emit_span_events;

const _: fn(&ObservabilityStartupSummary) -> bool =
    ObservabilityStartupSummary::tracing_filter_configured;

const _: fn(&ObservabilityStartupSummary) -> MetricsIdleTimeout =
    ObservabilityStartupSummary::metrics_idle_timeout;

const _: fn(&ServerName, DeploymentRegion, &ObservabilityConfig) -> ObservabilityStartupSummary =
    self::observability_startup_summary;
