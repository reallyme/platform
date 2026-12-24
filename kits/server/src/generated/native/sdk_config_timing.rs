// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_timing.proto. Do not edit.

/// Validated per-request timeout.
///
/// Requires a non-zero duration. Hosts must choose an appropriate upper bound
/// for each service or endpoint; this type imposes no shared maximum because
/// acceptable deadlines depend on the workload.
///
/// # Examples
///
/// ```rust
/// use std::time::Duration;
///
/// use reallyme_server_kit::config::{RequestTimeout, TimeoutConfig};
///
/// let request_timeout = RequestTimeout::new(Duration::from_secs(2))?;
/// let timeout_config = TimeoutConfig::new(request_timeout);
///
/// assert_eq!(
///     timeout_config.request_timeout().as_duration(),
///     Duration::from_secs(2)
/// );
/// # Ok::<(), reallyme_server_kit::config::ConfigError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestTimeout(Duration);

/// Validated metrics idle timeout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetricsIdleTimeout(Duration);

/// Shared timeout configuration used by runtime middleware.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeoutConfig {
    request_timeout: RequestTimeout,
}

const _: fn(Duration) -> Result<RequestTimeout, ConfigError> = RequestTimeout::new;

const _: fn(RequestTimeout) -> Duration = RequestTimeout::as_duration;

const _: fn(Duration) -> Result<MetricsIdleTimeout, ConfigError> = MetricsIdleTimeout::new;

const _: fn(MetricsIdleTimeout) -> Duration = MetricsIdleTimeout::as_duration;

const _: fn(RequestTimeout) -> TimeoutConfig = TimeoutConfig::new;

const _: fn(&TimeoutConfig) -> RequestTimeout = TimeoutConfig::request_timeout;

/// Minimum metrics idle timeout to avoid excessive metric series churn.
pub const MINIMUM_METRICS_IDLE_TIMEOUT: Duration = Duration::from_secs(10);
