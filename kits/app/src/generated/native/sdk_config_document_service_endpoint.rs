// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_config_document_service_endpoint.proto. Do not edit.

/// Typed service-locator resolution error.
#[derive(Debug, thiserror::Error, Clone, Copy, PartialEq, Eq)]
#[error("service endpoint resolution failed")]
pub struct AppServiceEndpointResolutionError {
    reason: AppServiceEndpointResolutionErrorReason,
}

/// Validated HTTPS service endpoint, with plaintext allowed only on loopback.
#[derive(Clone, PartialEq, Eq)]
pub struct AppServiceEndpointUrl(String);

/// Validated source for a downstream service endpoint set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppServiceEndpointSource {
    source: AppServiceEndpointSourceKind,
    endpoint_selection: AppServiceEndpointSelection,
}

/// Static service endpoint list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppServiceStaticEndpoints {
    endpoints: Vec<AppServiceEndpointUrl>,
}

/// Endpoint set returned by a runtime service-locator resolver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppServiceLocatedEndpoints {
    endpoints: Vec<AppServiceEndpointUrl>,
}

/// Low-cardinality service-locator resolution failure reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppServiceEndpointResolutionErrorReason {
    /// The resolver does not support the requested locator provider.
    UnsupportedLocatorProvider,
    /// The resolver is not ready or has no discovery source available.
    ResolverUnavailable,
    /// The locator matched no currently available endpoints.
    EndpointNotFound,
    /// The discovery source returned an invalid endpoint set.
    InvalidEndpointSet,
    /// The discovery source returned an invalid endpoint URL.
    InvalidEndpointUrl,
}

/// Endpoint selection policy for static or located endpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppServiceEndpointSelection {
    /// Prefer the first/nearest endpoint.
    NearestNode,
    /// Rotate primary endpoint per request.
    RoundRobin,
    /// Use endpoints as ordered failover candidates.
    Failover,
}

/// Runtime service-locator resolver supplied by the host process.
///
/// App crates use this trait to stay independent of the concrete discovery
/// adapter. Native servers can back it with Tailscale Services metadata,
/// MagicDNS, or Tailscale LAN announcements without teaching app config about
/// those transport details.
pub trait AppServiceEndpointResolver: Send + Sync {
    /// Resolves a locator into concrete HTTP(S) endpoint URLs.
    fn resolve(
        &self,
        locator: &AppServiceLocator,
    ) -> Result<AppServiceLocatedEndpoints, AppServiceEndpointResolutionError>;
}

const _: fn(
    AppServiceEndpointSourceDocument,
) -> Result<AppServiceEndpointSource, AppConfigDocumentError> =
    AppServiceEndpointSource::from_document;

const _: fn(&AppServiceEndpointSource) -> AppServiceEndpointSelection =
    AppServiceEndpointSource::endpoint_selection;

const _: fn(&AppServiceEndpointSource) -> Option<&AppServiceStaticEndpoints> =
    AppServiceEndpointSource::static_endpoints;

const _: fn(&AppServiceEndpointSource) -> Option<&AppServiceLocator> =
    AppServiceEndpointSource::locator;

const _: fn(&AppServiceEndpointSource) -> Option<&AppServiceEndpointUrl> =
    AppServiceEndpointSource::primary_static_endpoint;

const _: fn(
    AppServiceLocatedEndpoints,
    AppServiceEndpointSelection,
) -> Result<AppServiceEndpointSource, AppServiceEndpointResolutionError> =
    AppServiceEndpointSource::from_located_endpoints;

const _: fn(
    Vec<AppServiceEndpointUrl>,
) -> Result<AppServiceStaticEndpoints, AppConfigDocumentError> = AppServiceStaticEndpoints::new;

const _: fn(&AppServiceStaticEndpoints) -> &[AppServiceEndpointUrl] =
    AppServiceStaticEndpoints::endpoints;

const _: fn(
    Vec<AppServiceEndpointUrl>,
) -> Result<AppServiceLocatedEndpoints, AppServiceEndpointResolutionError> =
    AppServiceLocatedEndpoints::new;

const _: fn(&AppServiceLocatedEndpoints) -> &[AppServiceEndpointUrl] =
    AppServiceLocatedEndpoints::endpoints;

const _: fn(AppServiceEndpointResolutionErrorReason) -> AppServiceEndpointResolutionError =
    AppServiceEndpointResolutionError::new;

const _: fn(AppServiceEndpointResolutionError) -> AppServiceEndpointResolutionErrorReason =
    AppServiceEndpointResolutionError::reason;

const _: fn(&AppServiceEndpointUrl) -> &str = AppServiceEndpointUrl::as_str;

const _: fn(&str) -> Result<AppServiceEndpointSelection, AppConfigDocumentError> =
    AppServiceEndpointSelection::parse;

impl AppServiceEndpointSelection {
    /// Returns the stable endpoint-selection token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NearestNode => "nearest_node",
            Self::RoundRobin => "round_robin",
            Self::Failover => "failover",
        }
    }
    pub(super) fn from_label(value: &str) -> Option<Self> {
        match value {
            "nearest_node" => Some(Self::NearestNode),
            "round_robin" => Some(Self::RoundRobin),
            "failover" => Some(Self::Failover),
            _ => None,
        }
    }
}
