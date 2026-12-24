// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_http3.proto. Do not edit.

/// HTTP/3 over QUIC runtime configuration.
///
/// HTTP/3 is intentionally modeled separately from the TCP HTTP listener
/// because it uses UDP, TLS, ALPN, different load-balancer behavior, and
/// different operational firewall assumptions. The host supplies the TLS
/// identity for both listeners through its HTTP server specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Http3ServerConfig {
    enabled: bool,
}

const _: fn() -> Http3ServerConfig = Http3ServerConfig::disabled;

const _: fn() -> Result<Http3ServerConfig, ConfigError> = Http3ServerConfig::enable;

const _: fn(Http3ServerConfig) -> bool = Http3ServerConfig::enabled;
