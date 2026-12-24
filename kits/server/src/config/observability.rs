// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use thiserror::Error;

use super::environment::ServiceEnvironment;
use super::error::{ConfigError, ConfigValidationErrorReason, ObservabilityConfigField};
use super::timing::MetricsIdleTimeout;

include!("../generated/native/sdk_config_observability.rs");

impl HttpRequestLogField {
    /// Returns the stable config token for this field.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ListenerName => "listener_name",
            Self::ExternalHost => "external_host",
            Self::ExternalProto => "external_proto",
            Self::ExternalPort => "external_port",
            Self::ExternalOrigin => "external_origin",
            Self::NormalizedClientIp => "normalized_client_ip",
        }
    }
}

impl FromStr for HttpRequestLogField {
    type Err = HttpRequestLogFieldParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "listener_name" => Ok(Self::ListenerName),
            "external_host" => Ok(Self::ExternalHost),
            "external_proto" => Ok(Self::ExternalProto),
            "external_port" => Ok(Self::ExternalPort),
            "external_origin" => Ok(Self::ExternalOrigin),
            "normalized_client_ip" => Ok(Self::NormalizedClientIp),
            _ => Err(HttpRequestLogFieldParseError::UnsupportedValue),
        }
    }
}

impl HttpRequestLogFields {
    /// Returns the fail-closed default selection.
    pub const fn defaults() -> Self {
        Self {
            listener_name: false,
            external_host: false,
            external_proto: false,
            external_port: false,
            external_origin: false,
            normalized_client_ip: false,
        }
    }

    /// Returns a copy with the selected field enabled.
    pub const fn with_field(mut self, field: HttpRequestLogField) -> Self {
        match field {
            HttpRequestLogField::ListenerName => self.listener_name = true,
            HttpRequestLogField::ExternalHost => self.external_host = true,
            HttpRequestLogField::ExternalProto => self.external_proto = true,
            HttpRequestLogField::ExternalPort => self.external_port = true,
            HttpRequestLogField::ExternalOrigin => self.external_origin = true,
            HttpRequestLogField::NormalizedClientIp => self.normalized_client_ip = true,
        }

        self
    }

    /// Returns whether `listener.name` is enabled.
    pub const fn listener_name(self) -> bool {
        self.listener_name
    }

    /// Returns whether normalized external host logging is enabled.
    pub const fn external_host(self) -> bool {
        self.external_host
    }

    /// Returns whether normalized external proto logging is enabled.
    pub const fn external_proto(self) -> bool {
        self.external_proto
    }

    /// Returns whether normalized external port logging is enabled.
    pub const fn external_port(self) -> bool {
        self.external_port
    }

    /// Returns whether normalized external origin logging is enabled.
    pub const fn external_origin(self) -> bool {
        self.external_origin
    }

    /// Returns whether normalized client IP logging is enabled.
    pub const fn normalized_client_ip(self) -> bool {
        self.normalized_client_ip
    }
}

impl FromStr for HttpRequestLogMode {
    type Err = HttpRequestLogModeParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "disabled" => Ok(Self::Disabled),
            "errors_only" => Ok(Self::ErrorsOnly),
            "sampled" => Ok(Self::Sampled),
            "all" => Ok(Self::All),
            _ => Err(HttpRequestLogModeParseError::UnsupportedValue),
        }
    }
}

impl HttpRequestLoggingConfig {
    /// Returns the default HTTP request logging profile.
    pub const fn defaults() -> Self {
        Self {
            mode: HttpRequestLogMode::All,
            sample_rate: 1.0,
            slow_request_threshold: None,
            fields: HttpRequestLogFields::defaults(),
        }
    }

    /// Constructs validated HTTP request logging configuration.
    pub fn new(
        mode: HttpRequestLogMode,
        sample_rate: Option<f64>,
        slow_request_threshold: Option<Duration>,
    ) -> Result<Self, ConfigError> {
        let sample_rate = sample_rate.unwrap_or(1.0);
        if !(0.0..=1.0).contains(&sample_rate) {
            return Err(ConfigError::InvalidObservabilityConfig {
                field: ObservabilityConfigField::HttpRequestLogSampleRate,
                reason: if sample_rate < 0.0 {
                    ConfigValidationErrorReason::MustBeAtLeastMinimum
                } else {
                    ConfigValidationErrorReason::MustBeLessThanOrEqualToMaximum
                },
            });
        }

        if slow_request_threshold.is_some_and(|threshold| threshold.is_zero()) {
            return Err(ConfigError::InvalidObservabilityConfig {
                field: ObservabilityConfigField::HttpSlowRequestThreshold,
                reason: ConfigValidationErrorReason::MustBeGreaterThanZero,
            });
        }

        Ok(Self {
            mode,
            sample_rate,
            slow_request_threshold,
            fields: HttpRequestLogFields::defaults(),
        })
    }

    /// Returns a copy with explicit structured access-log field selection.
    pub const fn with_fields(mut self, fields: HttpRequestLogFields) -> Self {
        self.fields = fields;
        self
    }

    /// Returns the configured request-log mode.
    pub fn mode(&self) -> HttpRequestLogMode {
        self.mode
    }

    /// Returns the configured sampling rate in the inclusive range `0.0..=1.0`.
    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }

    /// Returns the optional slow-request threshold.
    pub fn slow_request_threshold(&self) -> Option<Duration> {
        self.slow_request_threshold
    }

    /// Returns the structured access-log field selection.
    pub fn fields(&self) -> HttpRequestLogFields {
        self.fields
    }
}

impl FromStr for LogFormat {
    type Err = LogFormatParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        // Log format values are parsed case-insensitively so deployment
        // tooling can provide conventional uppercase env-style values without
        // forcing each consuming service to normalize them first.
        if value.eq_ignore_ascii_case("json") {
            Ok(Self::Json)
        } else if value.eq_ignore_ascii_case("plain_text") || value.eq_ignore_ascii_case("pretty") {
            Ok(Self::PlainText)
        } else {
            Err(LogFormatParseError::UnsupportedValue)
        }
    }
}

impl fmt::Debug for ObservabilityConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ObservabilityConfig")
            .field("service_environment", &self.service_environment)
            .field("log_format", &self.log_format)
            .field("emit_span_events", &self.emit_span_events)
            .field(
                "tracing_filter_configured",
                &!self.tracing_filter_directives.is_empty(),
            )
            .field("metrics_idle_timeout", &self.metrics_idle_timeout)
            .field("request_logging", &self.request_logging)
            .finish()
    }
}

impl ObservabilityConfig {
    /// Constructs validated observability configuration.
    ///
    /// The tracing filter directives belong here because they configure the
    /// runtime logging/telemetry system itself. Service-specific environment
    /// variable names used to load them do not belong here.
    pub fn new(
        service_environment: ServiceEnvironment,
        log_format: LogFormat,
        emit_span_events: bool,
        tracing_filter_directives: String,
        metrics_idle_timeout: MetricsIdleTimeout,
    ) -> Result<Self, ConfigError> {
        if tracing_filter_directives.trim().is_empty() {
            return Err(ConfigError::InvalidObservabilityConfig {
                field: ObservabilityConfigField::TracingFilterDirectives,
                reason: ConfigValidationErrorReason::MustBeNonEmpty,
            });
        }

        Ok(Self {
            service_environment,
            log_format,
            emit_span_events,
            tracing_filter_directives,
            metrics_idle_timeout,
            request_logging: HttpRequestLoggingConfig::defaults(),
        })
    }

    /// Returns a copy of this config with validated HTTP request logging settings.
    pub fn with_http_request_logging(mut self, request_logging: HttpRequestLoggingConfig) -> Self {
        self.request_logging = request_logging;
        self
    }

    /// Returns the service environment.
    pub fn service_environment(&self) -> ServiceEnvironment {
        self.service_environment
    }

    /// Returns the log format.
    pub fn log_format(&self) -> LogFormat {
        self.log_format
    }

    /// Returns whether tracing span lifecycle events should be emitted.
    pub fn emit_span_events(&self) -> bool {
        self.emit_span_events
    }

    /// Returns the tracing filter directives.
    pub fn tracing_filter_directives(&self) -> &str {
        self.tracing_filter_directives.as_str()
    }

    /// Returns the metrics idle timeout.
    pub fn metrics_idle_timeout(&self) -> MetricsIdleTimeout {
        self.metrics_idle_timeout
    }

    /// Returns HTTP request logging settings.
    pub fn request_logging(&self) -> HttpRequestLoggingConfig {
        self.request_logging
    }

    /// Returns a startup-safe configuration summary.
    pub fn startup_summary(&self) -> ObservabilityConfigSummary {
        ObservabilityConfigSummary {
            service_environment: self.service_environment,
            log_format: self.log_format,
            emit_span_events: self.emit_span_events,
            tracing_filter_configured: !self.tracing_filter_directives.trim().is_empty(),
            metrics_idle_timeout: self.metrics_idle_timeout,
            request_logging: self.request_logging,
        }
    }
}

impl ObservabilityConfigSummary {
    /// Returns the service environment.
    pub fn service_environment(&self) -> ServiceEnvironment {
        self.service_environment
    }

    /// Returns the log format.
    pub fn log_format(&self) -> LogFormat {
        self.log_format
    }

    /// Returns whether tracing span lifecycle events should be emitted.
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

    /// Returns HTTP request logging settings.
    pub fn request_logging(&self) -> HttpRequestLoggingConfig {
        self.request_logging
    }
}
