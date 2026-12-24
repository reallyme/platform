// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::config::{LogFormat, MetricsIdleTimeout, ObservabilityConfig};
use crate::startup::{DeploymentRegion, ServerName};

include!("../generated/native/sdk_observability_startup.rs");

impl ObservabilityStartupSummary {
    /// Returns the validated server name.
    pub fn server_name(&self) -> &str {
        self.server_name.as_str()
    }

    /// Returns the validated deployment region.
    pub fn deployment_region(&self) -> &DeploymentRegion {
        &self.deployment_region
    }

    /// Returns the configured log format.
    pub fn log_format(&self) -> LogFormat {
        self.log_format
    }

    /// Returns whether span lifecycle events should be emitted.
    pub fn emit_span_events(&self) -> bool {
        self.emit_span_events
    }

    /// Returns whether a non-empty tracing filter was configured.
    pub fn tracing_filter_configured(&self) -> bool {
        self.tracing_filter_configured
    }

    /// Returns the metrics idle timeout.
    pub fn metrics_idle_timeout(&self) -> MetricsIdleTimeout {
        self.metrics_idle_timeout
    }
}

/// Builds a startup-safe observability summary.
pub fn observability_startup_summary(
    server_name: &ServerName,
    deployment_region: DeploymentRegion,
    config: &ObservabilityConfig,
) -> ObservabilityStartupSummary {
    ObservabilityStartupSummary {
        server_name: server_name.as_str().to_owned(),
        deployment_region,
        log_format: config.log_format(),
        emit_span_events: config.emit_span_events(),
        tracing_filter_configured: !config.tracing_filter_directives().trim().is_empty(),
        metrics_idle_timeout: config.metrics_idle_timeout(),
    }
}

#[cfg(test)]
#[path = "startup_tests.rs"]
mod tests;
