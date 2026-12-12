// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use axum::http::{HeaderMap, HeaderName, Method, Uri, header, uri::Authority};
use thiserror::Error;
use url::Url;

use crate::error::RequestError;
use crate::limits::McpRequestLimit;
use axum::http::request::Parts;
use rmcp::model::CallToolResult;
use std::sync::Arc;

type InvalidArguments = dyn Fn(&Parts, &str) -> Option<CallToolResult> + Send + Sync;

const ALLOWLIST_LIMIT: usize = 64;
const MAX_ORIGIN_BYTES: usize = 512;
const PROTOCOL_HEADER: &str = "mcp-protocol-version";

/// Host and browser origins allowed to reach the native MCP endpoint.
///
/// Browser origins are matched exactly against their serialized HTTP(S) form.
/// Requests without an Origin header may proceed to the host's authentication
/// policy. The native transport separately validates the destination authority.
#[derive(Clone, Default)]
pub struct McpEndpointPolicy {
    pub(crate) origins: Vec<String>,
    pub(crate) hosts: Option<Vec<String>>,
    pub(crate) limit: McpRequestLimit,
    pub(crate) invalid_arguments: Option<Arc<InvalidArguments>>,
}

impl McpEndpointPolicy {
    /// Allow exact browser origins, such as `https://console.example`.
    ///
    /// # Errors
    ///
    /// Returns a typed policy error for invalid origins or too many entries.
    pub fn with_origins(mut self, origins: &[&str]) -> Result<Self, McpPolicyError> {
        if origins.len() > ALLOWLIST_LIMIT {
            return Err(McpPolicyError(McpPolicyErrorReason::TooManyEntries));
        }
        self.origins = origins
            .iter()
            .map(|origin| {
                if origin.len() > MAX_ORIGIN_BYTES {
                    return Err(McpPolicyError(McpPolicyErrorReason::InvalidOrigin));
                }
                let url = Url::parse(origin)
                    .map_err(|_| McpPolicyError(McpPolicyErrorReason::InvalidOrigin))?;
                if !matches!(url.scheme(), "https" | "http")
                    || url.origin().ascii_serialization() != *origin
                {
                    return Err(McpPolicyError(McpPolicyErrorReason::InvalidOrigin));
                }
                Ok((*origin).to_owned())
            })
            .collect::<Result<_, _>>()?;
        Ok(self)
    }

    /// Replace the native transport's loopback-only Host allowlist.
    ///
    /// # Errors
    ///
    /// Returns a typed policy error for an empty list, invalid authorities, or too many entries.
    pub fn with_hosts(mut self, hosts: &[&str]) -> Result<Self, McpPolicyError> {
        if hosts.len() > ALLOWLIST_LIMIT {
            return Err(McpPolicyError(McpPolicyErrorReason::TooManyEntries));
        }
        if hosts.is_empty() {
            return Err(McpPolicyError(McpPolicyErrorReason::InvalidAuthority));
        }
        self.hosts = Some(
            hosts
                .iter()
                .map(|host| {
                    if host.len() > MAX_ORIGIN_BYTES
                        || host.contains('@')
                        || host.parse::<Authority>().is_err()
                    {
                        return Err(McpPolicyError(McpPolicyErrorReason::InvalidAuthority));
                    }
                    Ok((*host).to_owned())
                })
                .collect::<Result<_, _>>()?,
        );
        Ok(self)
    }

    /// Use the byte limit required by this endpoint's generated operations.
    #[must_use]
    pub fn with_request_limit(mut self, limit: McpRequestLimit) -> Self {
        self.limit = limit;
        self
    }

    /// Map unambiguous invalid arguments to a generated application failure.
    ///
    /// The callback sees the host's authenticated request extensions and the
    /// requested tool name. Return a result only for an authorized, implemented
    /// tool. The callback never receives the invalid arguments, and the tool
    /// operation will not be dispatched.
    #[must_use]
    pub fn with_invalid_tool_arguments(
        mut self,
        handler: impl Fn(&Parts, &str) -> Option<CallToolResult> + Send + Sync + 'static,
    ) -> Self {
        self.invalid_arguments = Some(Arc::new(handler));
        self
    }

    pub(crate) fn check(
        &self,
        method: &Method,
        uri: &Uri,
        headers: &HeaderMap,
        stateful: bool,
    ) -> Result<(), RequestError> {
        self.check_authority(uri, headers)?;
        if let Some(origin) = singleton(headers, header::ORIGIN, RequestError::Origin)?
            && !self.origins.iter().any(|allowed| allowed == origin)
        {
            return Err(RequestError::Origin);
        }
        if method != Method::POST {
            return if stateful && matches!(*method, Method::GET | Method::DELETE) {
                Ok(())
            } else {
                Err(RequestError::Method)
            };
        }
        let accept = headers.get_all(header::ACCEPT);
        if !["application/json", "text/event-stream"]
            .iter()
            .all(|media| {
                accept
                    .iter()
                    .filter_map(|value| value.to_str().ok())
                    .flat_map(|value| value.split(','))
                    .any(|item| accepts(item, media))
            })
        {
            return Err(RequestError::Accept);
        }
        let media_type = singleton(headers, header::CONTENT_TYPE, RequestError::ContentType)?;
        if !media_type.is_some_and(content_type) {
            return Err(RequestError::ContentType);
        }
        singleton(
            headers,
            HeaderName::from_static(PROTOCOL_HEADER),
            RequestError::ProtocolVersion,
        )?;
        Ok(())
    }

    fn check_authority(&self, uri: &Uri, headers: &HeaderMap) -> Result<(), RequestError> {
        let host = singleton(headers, header::HOST, RequestError::Authority)?
            .map(str::parse::<Authority>)
            .transpose()
            .map_err(|_| RequestError::Authority)?;
        if let (Some(host), Some(target)) = (&host, uri.authority())
            && !host.as_str().eq_ignore_ascii_case(target.as_str())
        {
            return Err(RequestError::Authority);
        }
        let authority = host
            .as_ref()
            .or(uri.authority())
            .ok_or(RequestError::Authority)?;
        let allowed = match &self.hosts {
            Some(allowed) => allowed.iter().any(|configured| {
                configured.parse::<Authority>().is_ok_and(|configured| {
                    configured.host().eq_ignore_ascii_case(authority.host())
                        && configured
                            .port_u16()
                            .is_none_or(|port| authority.port_u16() == Some(port))
                })
            }),
            None => ["localhost", "127.0.0.1", "[::1]"]
                .iter()
                .any(|host| host.eq_ignore_ascii_case(authority.host())),
        };
        if allowed && !authority.as_str().contains('@') {
            Ok(())
        } else {
            Err(RequestError::Authority)
        }
    }
}

fn singleton(
    headers: &HeaderMap,
    name: HeaderName,
    error: RequestError,
) -> Result<Option<&str>, RequestError> {
    let mut values = headers.get_all(name).iter();
    let Some(first) = values.next() else {
        return Ok(None);
    };
    if values.next().is_some() {
        return Err(error);
    }
    first
        .to_str()
        .ok()
        .filter(|value| !value.contains(','))
        .map(Some)
        .ok_or(error)
}

fn content_type(value: &str) -> bool {
    let mut parts = value.split(';');
    parts
        .next()
        .is_some_and(|media| media.trim().eq_ignore_ascii_case("application/json"))
        && parts.all(|parameter| {
            parameter.trim().eq_ignore_ascii_case("charset=utf-8")
                || parameter.trim().eq_ignore_ascii_case("charset=\"utf-8\"")
        })
}

fn accepts(value: &str, expected: &str) -> bool {
    let mut parts = value.split(';');
    parts
        .next()
        .is_some_and(|media| media.trim().eq_ignore_ascii_case(expected))
        && parts.all(|parameter| {
            let Some((key, weight)) = parameter.trim().split_once('=') else {
                return false;
            };
            key.eq_ignore_ascii_case("q") && valid_weight(weight)
        })
}

fn valid_weight(weight: &str) -> bool {
    let (whole, fraction) = weight.split_once('.').unwrap_or((weight, ""));
    fraction.len() <= 3
        && fraction.bytes().all(|byte| byte.is_ascii_digit())
        && match whole {
            "0" => fraction.bytes().any(|byte| byte != b'0'),
            "1" => fraction.bytes().all(|byte| byte == b'0'),
            _ => false,
        }
}

/// A rejected host-owned MCP configuration setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("Invalid MCP endpoint policy ({0:?})")]
pub struct McpPolicyError(pub McpPolicyErrorReason);

/// Finite reasons for rejecting an MCP endpoint configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpPolicyErrorReason {
    /// A configured browser origin is not a serialized HTTP(S) origin.
    InvalidOrigin,
    /// An authority is invalid or the destination allowlist is empty.
    InvalidAuthority,
    /// The allowlist exceeds the maximum number of entries.
    TooManyEntries,
}
