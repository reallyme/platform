// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_observability.proto. Do not edit.

/// Bounded opt-in structured HTTP access-log field selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpRequestLogFields {
    listener_name: bool,
    external_host: bool,
    external_proto: bool,
    external_port: bool,
    external_origin: bool,
    normalized_client_ip: bool,
}

/// Typed HTTP request logging configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HttpRequestLoggingConfig {
    mode: HttpRequestLogMode,
    sample_rate: f64,
    slow_request_threshold: Option<Duration>,
    fields: HttpRequestLogFields,
}

/// Safe startup summary for observability configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservabilityConfigSummary {
    service_environment: ServiceEnvironment,
    log_format: LogFormat,
    emit_span_events: bool,
    tracing_filter_configured: bool,
    metrics_idle_timeout: MetricsIdleTimeout,
    request_logging: HttpRequestLoggingConfig,
}

/// Shared observability configuration.
///
/// This type must remain safe to include in startup summaries and config-derived
/// logs. It should never contain secrets, credentials, or tokens. The raw
/// tracing filter remains available to tracing initialization, but summary
/// types expose only whether it was configured so arbitrary deployment-provided
/// directives are not echoed into logs.
#[derive(Clone, PartialEq)]
pub struct ObservabilityConfig {
    service_environment: ServiceEnvironment,
    log_format: LogFormat,
    emit_span_events: bool,
    tracing_filter_directives: String,
    metrics_idle_timeout: MetricsIdleTimeout,
    request_logging: HttpRequestLoggingConfig,
}

/// Supported logging formats for server-process observability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    /// Structured JSON logs intended for production ingestion.
    Json,
    /// Human-readable logs intended for local development. Config loaders may
    /// accept `pretty` as an operator-friendly alias for this mode.
    PlainText,
}

/// Failure to parse an observability log format token.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum LogFormatParseError {
    /// The provided value does not match a supported log format token.
    #[error("log format value is unsupported")]
    UnsupportedValue,
}

/// Supported HTTP request-completion logging modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpRequestLogMode {
    /// Never emit per-request completion logs.
    Disabled,
    /// Emit completion logs only for HTTP error responses.
    ErrorsOnly,
    /// Emit completion logs for sampled successful requests and all error/slow requests.
    Sampled,
    /// Emit completion logs for every request.
    All,
}

/// Additional structured HTTP access-log fields that operators may opt into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpRequestLogField {
    /// `listener.name`
    ListenerName,
    /// Normalized external host, never a raw forwarded header value.
    ExternalHost,
    /// Normalized external scheme/proto, never a raw forwarded header value.
    ExternalProto,
    /// Normalized external port, when one was present.
    ExternalPort,
    /// Safely-derived normalized external origin/base URL.
    ExternalOrigin,
    /// Normalized client IP selected by trusted proxy policy.
    NormalizedClientIp,
}

/// Failure to parse an HTTP request-log field token.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum HttpRequestLogFieldParseError {
    /// The provided value does not match a supported field token.
    #[error("http request log field value is unsupported")]
    UnsupportedValue,
}

/// Failure to parse an HTTP request-log mode token.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum HttpRequestLogModeParseError {
    /// The provided value does not match a supported request-log mode token.
    #[error("http request log mode value is unsupported")]
    UnsupportedValue,
}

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
    pub(super) fn from_label(value: &str) -> Option<Self> {
        match value {
            "listener_name" => Some(Self::ListenerName),
            "external_host" => Some(Self::ExternalHost),
            "external_proto" => Some(Self::ExternalProto),
            "external_port" => Some(Self::ExternalPort),
            "external_origin" => Some(Self::ExternalOrigin),
            "normalized_client_ip" => Some(Self::NormalizedClientIp),
            _ => None,
        }
    }
}

const _: fn() -> HttpRequestLogFields = HttpRequestLogFields::defaults;

const _: fn(HttpRequestLogFields, HttpRequestLogField) -> HttpRequestLogFields =
    HttpRequestLogFields::with_field;

const _: fn(HttpRequestLogFields) -> bool = HttpRequestLogFields::listener_name;

const _: fn(HttpRequestLogFields) -> bool = HttpRequestLogFields::external_host;

const _: fn(HttpRequestLogFields) -> bool = HttpRequestLogFields::external_proto;

const _: fn(HttpRequestLogFields) -> bool = HttpRequestLogFields::external_port;

const _: fn(HttpRequestLogFields) -> bool = HttpRequestLogFields::external_origin;

const _: fn(HttpRequestLogFields) -> bool = HttpRequestLogFields::normalized_client_ip;

const _: fn() -> HttpRequestLoggingConfig = HttpRequestLoggingConfig::defaults;

type HttpRequestLoggingConfigNewSignature = fn(
    HttpRequestLogMode,
    Option<f64>,
    Option<Duration>,
) -> Result<HttpRequestLoggingConfig, ConfigError>;
const _: HttpRequestLoggingConfigNewSignature = HttpRequestLoggingConfig::new;

const _: fn(HttpRequestLoggingConfig, HttpRequestLogFields) -> HttpRequestLoggingConfig =
    HttpRequestLoggingConfig::with_fields;

const _: fn(&HttpRequestLoggingConfig) -> HttpRequestLogMode = HttpRequestLoggingConfig::mode;

const _: fn(&HttpRequestLoggingConfig) -> f64 = HttpRequestLoggingConfig::sample_rate;

const _: fn(&HttpRequestLoggingConfig) -> Option<Duration> =
    HttpRequestLoggingConfig::slow_request_threshold;

const _: fn(&HttpRequestLoggingConfig) -> HttpRequestLogFields = HttpRequestLoggingConfig::fields;

type ObservabilityConfigNewSignature = fn(
    ServiceEnvironment,
    LogFormat,
    bool,
    String,
    MetricsIdleTimeout,
) -> Result<ObservabilityConfig, ConfigError>;
const _: ObservabilityConfigNewSignature = ObservabilityConfig::new;

const _: fn(ObservabilityConfig, HttpRequestLoggingConfig) -> ObservabilityConfig =
    ObservabilityConfig::with_http_request_logging;

const _: fn(&ObservabilityConfig) -> ServiceEnvironment = ObservabilityConfig::service_environment;

const _: fn(&ObservabilityConfig) -> LogFormat = ObservabilityConfig::log_format;

const _: fn(&ObservabilityConfig) -> bool = ObservabilityConfig::emit_span_events;

const _: fn(&ObservabilityConfig) -> &str = ObservabilityConfig::tracing_filter_directives;

const _: fn(&ObservabilityConfig) -> MetricsIdleTimeout = ObservabilityConfig::metrics_idle_timeout;

const _: fn(&ObservabilityConfig) -> HttpRequestLoggingConfig =
    ObservabilityConfig::request_logging;

const _: fn(&ObservabilityConfig) -> ObservabilityConfigSummary =
    ObservabilityConfig::startup_summary;

const _: fn(&ObservabilityConfigSummary) -> ServiceEnvironment =
    ObservabilityConfigSummary::service_environment;

const _: fn(&ObservabilityConfigSummary) -> LogFormat = ObservabilityConfigSummary::log_format;

const _: fn(&ObservabilityConfigSummary) -> bool = ObservabilityConfigSummary::emit_span_events;

const _: fn(&ObservabilityConfigSummary) -> bool =
    ObservabilityConfigSummary::tracing_filter_configured;

const _: fn(&ObservabilityConfigSummary) -> MetricsIdleTimeout =
    ObservabilityConfigSummary::metrics_idle_timeout;

const _: fn(&ObservabilityConfigSummary) -> HttpRequestLoggingConfig =
    ObservabilityConfigSummary::request_logging;
