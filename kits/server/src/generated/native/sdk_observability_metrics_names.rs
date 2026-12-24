// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_observability_metrics_names.proto. Do not edit.

/// Stable observability metric names used by the server kit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricName {
    /// Total completed HTTP requests.
    HttpRequestCount,
    /// HTTP request duration in seconds.
    HttpRequestDurationSeconds,
    /// Total HTTP requests treated as errors.
    HttpErrorCount,
    /// Total HTTP requests rejected before handler execution.
    HttpRejectedCount,
    /// Total HTTP per-tier rate-limit decisions.
    HttpRateLimitDecisionCount,
    /// Total bounded runtime queue saturation events.
    RuntimeQueueSaturationCount,
    /// Total runtime app startup-check failures.
    RuntimeAppStartupFailureCount,
    /// Total runtime app cleanup failures or timeouts.
    RuntimeAppCleanupFailureCount,
    /// Static startup/build information gauge.
    StartupInfo,
    /// Current readiness state gauge.
    ReadinessState,
    /// Current runtime lifecycle phase gauge.
    RuntimePhase,
    /// Total service discovery resolution attempts.
    ServiceDiscoveryResolveCount,
    /// Live in-memory rate-limit buckets by listener.
    RateLimitBucketsLive,
    /// Total rate-limit registry mutex poison recoveries.
    RateLimitMutexPoisoned,
}

const _: fn(MetricName) -> &'static str = MetricName::as_str;
