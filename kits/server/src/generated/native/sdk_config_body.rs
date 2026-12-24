// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_body.proto. Do not edit.

/// Validated request body limit.
///
/// Requires a limit greater than zero. Hosts must choose an appropriate upper
/// bound for each service or endpoint; this type imposes no shared maximum
/// because acceptable body sizes depend on the workload.
///
/// # Examples
///
/// ```rust
/// use reallyme_server_kit::config::{BodyLimitConfig, RequestBodyLimitBytes};
///
/// let body_limit = RequestBodyLimitBytes::new(1024 * 1024)?;
/// let config = BodyLimitConfig::new(body_limit);
///
/// assert_eq!(config.request_body_limit().as_usize(), 1024 * 1024);
/// # Ok::<(), reallyme_server_kit::config::ConfigError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestBodyLimitBytes(NonZeroUsize);

/// Shared request body limit configuration.
///
/// This type intentionally does not implement `Default`. Apps should
/// either choose an explicit limit themselves or opt into the documented
/// server-kit baseline via `DEFAULT_REQUEST_BODY_LIMIT_BYTES` during their own
/// config loading path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyLimitConfig {
    request_body_limit: RequestBodyLimitBytes,
}

const _: fn(usize) -> Result<RequestBodyLimitBytes, ConfigError> = RequestBodyLimitBytes::new;

const _: fn(RequestBodyLimitBytes) -> usize = RequestBodyLimitBytes::as_usize;

const _: fn(RequestBodyLimitBytes) -> BodyLimitConfig = BodyLimitConfig::new;

const _: fn(&BodyLimitConfig) -> RequestBodyLimitBytes = BodyLimitConfig::request_body_limit;
