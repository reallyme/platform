// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_config.proto. Do not edit.

/// Validated Typesense HTTP endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypesenseEndpoint(String);

/// Connection and request defaults for Typesense.
pub struct TypesenseConfig {
    /// Candidate Typesense endpoints in preferred order (nearest first).
    endpoints: Vec<TypesenseEndpoint>,
    /// Endpoint selection and failover policy.
    endpoint_selection: TypesenseEndpointSelection,
    /// API key used for the connector. This value must not be logged.
    api_key: SecretString,
    /// Base request timeout for search and mutation traffic.
    request_timeout: Duration,
    /// Optional timeout override for bulk import requests.
    import_request_timeout: Option<Duration>,
    /// Maximum number of retries for transient failures.
    max_retries: u8,
    /// Initial backoff duration before the first retry.
    retry_initial_delay: Duration,
    /// Maximum backoff duration for exponential backoff.
    retry_max_delay: Duration,
    /// Jitter percentage applied on top of exponential backoff.
    retry_jitter_percent: u8,
    /// How long idle connections remain in the pool.
    pool_idle_timeout: Option<Duration>,
    /// TCP keepalive interval.
    tcp_keepalive: Option<Duration>,
    /// Whether to use HTTP/2 prior knowledge for endpoint negotiation.
    http2_prior_knowledge: bool,
    /// Whether to enable HTTP/2 adaptive flow control.
    http2_adaptive_window: bool,
    /// HTTP/2 keep-alive interval.
    http2_keep_alive_interval: Option<Duration>,
    /// Whether to enable gzip request/response compression.
    use_gzip: bool,
}

/// Configuration parsing error.
#[derive(Debug, Error)]
pub enum TypesenseConfigError {
    /// A config value failed validation.
    #[error("invalid typesense configuration")]
    Invalid {
        /// Stable machine-readable reason.
        reason: TypesenseConfigErrorReason,
    },
}

/// Stable reason for configuration validation failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypesenseConfigErrorReason {
    /// The endpoint was empty.
    EmptyEndpoint,
    /// The endpoint did not use an HTTP scheme.
    UnsupportedEndpointScheme,
    /// Plaintext HTTP is limited to local development endpoints.
    PlaintextEndpointNotLoopback,
    /// The endpoint failed URL parsing.
    MalformedEndpoint,
    /// The endpoint included embedded credentials in a userinfo segment.
    EndpointContainsUserInfo,
    /// The endpoint included a path component.
    EndpointContainsPath,
    /// The endpoint list was empty.
    EmptyEndpointList,
    /// The API key was empty.
    EmptyApiKey,
    /// The request timeout was zero.
    ZeroRequestTimeout,
    /// The endpoint list exceeded the bounded failover policy.
    InvalidEndpointCount,
    /// A request or import deadline was zero or excessive.
    InvalidRequestDeadline,
    /// Retry count, delays, or jitter were outside the bounded policy.
    InvalidRetryPolicy,
    /// A connection pooling or keepalive interval was outside the bounded policy.
    InvalidConnectionTiming,
}

/// Endpoint selection and failover behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypesenseEndpointSelection {
    /// Use the configured primary endpoint as-is.
    NearestNode,
    /// Rotate the primary candidate per request.
    RoundRobin,
    /// Retry sequentially across endpoints on retry.
    Failover,
}

impl TypesenseEndpoint {
    /// Parses and normalizes a Typesense endpoint.
    pub fn parse(raw: impl Into<String>) -> Result<Self, TypesenseConfigError> {
        Self::parse_impl(raw)
    }

    /// Returns the normalized endpoint string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

const _: fn(
    TypesenseEndpoint,
    SecretString,
    Duration,
) -> Result<TypesenseConfig, TypesenseConfigError> = TypesenseConfig::new;

const _: fn(
    Vec<TypesenseEndpoint>,
    SecretString,
    Duration,
) -> Result<TypesenseConfig, TypesenseConfigError> = TypesenseConfig::new_with_endpoints;

type TypesenseConfigValidateSignature = fn(&TypesenseConfig) -> Result<(), TypesenseConfigError>;
const _: TypesenseConfigValidateSignature = TypesenseConfig::validate;

impl TypesenseConfig {
    /// Sets the endpoint selection strategy.
    #[must_use]
    pub fn with_endpoint_selection(
        mut self,
        endpoint_selection: TypesenseEndpointSelection,
    ) -> Self {
        self.endpoint_selection = endpoint_selection;
        self
    }

    /// Replaces the endpoint list with validated candidates.
    ///
    /// The connector rejects an empty or excessive list before opening sockets.
    #[must_use]
    pub fn with_endpoints(mut self, endpoints: Vec<TypesenseEndpoint>) -> Self {
        self.endpoints = endpoints;
        self
    }

    /// Sets the import-request timeout.
    ///
    /// An invalid duration is rejected when the config is validated.
    #[must_use]
    pub fn with_import_request_timeout(mut self, import_request_timeout: Option<Duration>) -> Self {
        self.import_request_timeout = import_request_timeout;
        self
    }

    /// Sets the maximum number of retries for transient upstream and transport faults.
    #[must_use]
    pub fn with_max_retries(mut self, max_retries: u8) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Sets the initial backoff delay used in retry calculations.
    #[must_use]
    pub fn with_retry_initial_delay(mut self, retry_initial_delay: Duration) -> Self {
        self.retry_initial_delay = retry_initial_delay;
        self
    }

    /// Sets the upper bound for retry backoff delays.
    #[must_use]
    pub fn with_retry_max_delay(mut self, retry_max_delay: Duration) -> Self {
        self.retry_max_delay = retry_max_delay;
        self
    }

    /// Sets the jitter percentage for retry delays.
    #[must_use]
    pub fn with_retry_jitter_percent(mut self, retry_jitter_percent: u8) -> Self {
        self.retry_jitter_percent = retry_jitter_percent;
        self
    }

    /// Sets the pool idle timeout.
    #[must_use]
    pub const fn with_pool_idle_timeout(mut self, pool_idle_timeout: Option<Duration>) -> Self {
        self.pool_idle_timeout = pool_idle_timeout;
        self
    }

    /// Sets the TCP keepalive interval.
    #[must_use]
    pub const fn with_tcp_keepalive(mut self, tcp_keepalive: Option<Duration>) -> Self {
        self.tcp_keepalive = tcp_keepalive;
        self
    }

    /// Enables HTTP/2 prior knowledge.
    #[must_use]
    pub const fn with_http2_prior_knowledge(mut self, http2_prior_knowledge: bool) -> Self {
        self.http2_prior_knowledge = http2_prior_knowledge;
        self
    }

    /// Enables HTTP/2 adaptive windowing.
    #[must_use]
    pub const fn with_http2_adaptive_window(mut self, http2_adaptive_window: bool) -> Self {
        self.http2_adaptive_window = http2_adaptive_window;
        self
    }

    /// Sets the HTTP/2 keep-alive interval.
    #[must_use]
    pub const fn with_http2_keep_alive_interval(
        mut self,
        http2_keep_alive_interval: Option<Duration>,
    ) -> Self {
        self.http2_keep_alive_interval = http2_keep_alive_interval;
        self
    }

    /// Enables gzip transport compression.
    #[must_use]
    pub const fn with_gzip(mut self, use_gzip: bool) -> Self {
        self.use_gzip = use_gzip;
        self
    }

    /// Returns the configured endpoint selection strategy.
    #[must_use]
    pub const fn endpoint_selection(&self) -> TypesenseEndpointSelection {
        self.endpoint_selection
    }

    /// Returns all configured endpoints.
    #[must_use]
    pub fn endpoints(&self) -> &[TypesenseEndpoint] {
        &self.endpoints
    }

    /// Returns the API key secret wrapper.
    #[must_use]
    pub const fn api_key(&self) -> &SecretString {
        &self.api_key
    }

    /// Returns the configured request timeout used for search and mutation calls.
    #[must_use]
    pub const fn request_timeout(&self) -> Duration {
        self.request_timeout
    }

    /// Returns the configured import timeout override.
    #[must_use]
    pub const fn import_request_timeout(&self) -> Option<Duration> {
        self.import_request_timeout
    }

    /// Returns the configured maximum retries.
    #[must_use]
    pub const fn max_retries(&self) -> u8 {
        self.max_retries
    }

    /// Returns the configured initial retry backoff.
    #[must_use]
    pub const fn retry_initial_delay(&self) -> Duration {
        self.retry_initial_delay
    }

    /// Returns the configured maximum retry backoff.
    #[must_use]
    pub const fn retry_max_delay(&self) -> Duration {
        self.retry_max_delay
    }

    /// Returns the configured jitter percentage for retries.
    #[must_use]
    pub const fn retry_jitter_percent(&self) -> u8 {
        self.retry_jitter_percent
    }

    /// Returns the configured pool idle timeout.
    #[must_use]
    pub const fn pool_idle_timeout(&self) -> Option<Duration> {
        self.pool_idle_timeout
    }

    /// Returns the configured TCP keepalive interval.
    #[must_use]
    pub const fn tcp_keepalive(&self) -> Option<Duration> {
        self.tcp_keepalive
    }

    /// Returns whether HTTP/2 prior knowledge is enabled.
    #[must_use]
    pub const fn http2_prior_knowledge(&self) -> bool {
        self.http2_prior_knowledge
    }

    /// Returns whether HTTP/2 adaptive windowing is enabled.
    #[must_use]
    pub const fn http2_adaptive_window(&self) -> bool {
        self.http2_adaptive_window
    }

    /// Returns the configured HTTP/2 keep-alive interval.
    #[must_use]
    pub const fn http2_keep_alive_interval(&self) -> Option<Duration> {
        self.http2_keep_alive_interval
    }

    /// Returns whether gzip is enabled.
    #[must_use]
    pub const fn use_gzip(&self) -> bool {
        self.use_gzip
    }
}
