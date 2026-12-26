// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_layers_security_origin.proto. Do not edit.

/// Normalized client IP extracted from trusted proxy metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForwardedClientIp(pub(super) IpAddr);

/// Normalized external host authority selected from trusted proxy metadata or the direct request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardedHost(HostAuthority);

/// Safely-derived external request origin assembled from normalized scheme and authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalRequestOrigin {
    host: ForwardedHost,
    proto: ForwardedProto,
}

/// Normalized external scheme selected from trusted proxy metadata or the direct request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForwardedProto {
    /// HTTP.
    Http,
    /// HTTPS.
    Https,
}

const _: fn(ForwardedClientIp) -> IpAddr = ForwardedClientIp::into_ip_addr;

const _: fn(HostAuthority) -> ForwardedHost = ForwardedHost::new;

const _: fn(&ForwardedHost) -> &HostAuthority = ForwardedHost::authority;

const _: fn(&ForwardedHost) -> &str = ForwardedHost::host;

const _: fn(&ForwardedHost) -> Option<NetworkPort> = ForwardedHost::port;

const _: fn(ForwardedProto) -> bool = ForwardedProto::is_https;

impl ForwardedProto {
    /// Returns the stable lowercase scheme string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Https => "https",
        }
    }
    pub(super) fn from_label(value: &str) -> Option<Self> {
        match value {
            "http" => Some(Self::Http),
            "https" => Some(Self::Https),
            _ => None,
        }
    }
}

const _: fn(ForwardedHost, ForwardedProto) -> ExternalRequestOrigin = ExternalRequestOrigin::new;

const _: fn(&ExternalRequestOrigin) -> &ForwardedHost = ExternalRequestOrigin::host;

const _: fn(&ExternalRequestOrigin) -> ForwardedProto = ExternalRequestOrigin::proto;

const _: fn(&ExternalRequestOrigin) -> Option<NetworkPort> = ExternalRequestOrigin::port;

const _: fn(&ExternalRequestOrigin) -> String = ExternalRequestOrigin::base_url;
