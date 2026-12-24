// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_http_server.proto. Do not edit.

/// Shared HTTP server runtime configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpServerConfig {
    bind_address: BindAddress,
    cors: CorsConfig,
    timeout: TimeoutConfig,
    body_limit: BodyLimitConfig,
    concurrency_limit: RuntimeConcurrencyLimit,
    connection_limits: ConnectionLimitConfig,
    stream_limits: StreamLimits,
    transport_timeouts: HttpTransportTimeouts,
    http3: Http3ServerConfig,
    security: HttpSecurityConfig,
}

/// Safe startup summary for HTTP server configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpServerConfigSummary {
    bind_address: BindAddress,
    timeout: TimeoutConfig,
    body_limit: BodyLimitConfig,
    cors: CorsConfig,
    concurrency_limit: RuntimeConcurrencyLimit,
    connection_limits: ConnectionLimitConfig,
    stream_limits: StreamLimits,
    http3: Http3ServerConfig,
    security: HttpSecurityConfig,
}

type HttpServerConfigNewSignature =
    fn(BindAddress, CorsConfig, TimeoutConfig, BodyLimitConfig) -> HttpServerConfig;
const _: HttpServerConfigNewSignature = HttpServerConfig::new;

type HttpServerConfigWithConcurrencyLimitSignature = fn(
    BindAddress,
    CorsConfig,
    TimeoutConfig,
    BodyLimitConfig,
    RuntimeConcurrencyLimit,
) -> HttpServerConfig;
const _: HttpServerConfigWithConcurrencyLimitSignature = HttpServerConfig::with_concurrency_limit;

const _: fn(HttpServerConfig, Http3ServerConfig) -> HttpServerConfig =
    HttpServerConfig::with_http3_config;

const _: fn(HttpServerConfig, HttpSecurityConfig) -> HttpServerConfig =
    HttpServerConfig::with_security_config;

const _: fn(HttpServerConfig, StreamLimits) -> HttpServerConfig =
    HttpServerConfig::with_stream_limits;

const _: fn(HttpServerConfig, ConnectionLimitConfig) -> HttpServerConfig =
    HttpServerConfig::with_connection_limits;

const _: fn(HttpServerConfig, HttpTransportTimeouts) -> HttpServerConfig =
    HttpServerConfig::with_transport_timeouts;

const _: fn(&HttpServerConfig) -> HttpTransportTimeouts = HttpServerConfig::transport_timeouts;

const _: fn(&HttpServerConfig) -> BindAddress = HttpServerConfig::bind_address;

const _: fn(&HttpServerConfig) -> &CorsConfig = HttpServerConfig::cors;

const _: fn(&HttpServerConfig) -> TimeoutConfig = HttpServerConfig::timeout;

const _: fn(&HttpServerConfig) -> BodyLimitConfig = HttpServerConfig::body_limit;

const _: fn(&HttpServerConfig) -> RuntimeConcurrencyLimit = HttpServerConfig::concurrency_limit;

const _: fn(&HttpServerConfig) -> StreamLimits = HttpServerConfig::stream_limits;

const _: fn(&HttpServerConfig) -> ConnectionLimitConfig = HttpServerConfig::connection_limits;

const _: fn(&HttpServerConfig) -> Http3ServerConfig = HttpServerConfig::http3;

const _: fn(&HttpServerConfig) -> &HttpSecurityConfig = HttpServerConfig::security;

const _: fn(&HttpServerConfig) -> HttpServerConfigSummary = HttpServerConfig::startup_summary;

const _: fn(&HttpServerConfigSummary) -> BindAddress = HttpServerConfigSummary::bind_address;

const _: fn(&HttpServerConfigSummary) -> TimeoutConfig = HttpServerConfigSummary::timeout;

const _: fn(&HttpServerConfigSummary) -> BodyLimitConfig = HttpServerConfigSummary::body_limit;

const _: fn(&HttpServerConfigSummary) -> &CorsConfig = HttpServerConfigSummary::cors;

const _: fn(&HttpServerConfigSummary) -> RuntimeConcurrencyLimit =
    HttpServerConfigSummary::concurrency_limit;

const _: fn(&HttpServerConfigSummary) -> StreamLimits = HttpServerConfigSummary::stream_limits;

const _: fn(&HttpServerConfigSummary) -> ConnectionLimitConfig =
    HttpServerConfigSummary::connection_limits;

const _: fn(&HttpServerConfigSummary) -> Http3ServerConfig = HttpServerConfigSummary::http3;

const _: fn(&HttpServerConfigSummary) -> &HttpSecurityConfig = HttpServerConfigSummary::security;
