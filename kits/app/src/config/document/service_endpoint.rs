// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::error::{AppConfigDocumentError, AppConfigDocumentErrorReason};
use super::url::validate_secure_url;

mod locator;
mod validation;

pub use locator::{
    AppServiceEndpointScheme, AppServiceLocator, AppServiceLocatorProvider, TailscaleServiceLocator,
};

const MAX_ENDPOINTS: usize = 16;
const MAX_LOCATOR_TAGS: usize = 16;
const MAX_IDENTIFIER_BYTES: usize = 64;

include!("../../generated/documents/app_service_endpoint_source_document.rs");

include!("../../generated/documents/app_service_locator_document.rs");

include!("../../generated/native/sdk_config_document_service_endpoint.rs");

impl AppServiceEndpointSource {
    /// Builds a validated endpoint source from a raw config document.
    pub fn from_document(
        document: AppServiceEndpointSourceDocument,
    ) -> Result<Self, AppConfigDocumentError> {
        let endpoint_selection = document
            .endpoint_selection
            .as_deref()
            .map(AppServiceEndpointSelection::parse)
            .transpose()?
            .unwrap_or(AppServiceEndpointSelection::NearestNode);

        let has_base_url = document.base_url.is_some();
        let has_endpoints = !document.endpoints.is_empty();
        if has_base_url && has_endpoints {
            return Err(AppConfigDocumentError::new(
                AppConfigDocumentErrorReason::InvalidServiceEndpointSource,
            ));
        }

        let static_endpoints = if let Some(base_url) = document.base_url {
            Some(AppServiceStaticEndpoints::new(vec![
                AppServiceEndpointUrl::new(base_url)?,
            ])?)
        } else if has_endpoints {
            Some(AppServiceStaticEndpoints::new(
                document
                    .endpoints
                    .into_iter()
                    .map(AppServiceEndpointUrl::new)
                    .collect::<Result<Vec<_>, _>>()?,
            )?)
        } else {
            None
        };
        let locator = document
            .locator
            .map(AppServiceLocator::from_document)
            .transpose()?;

        let source = match (static_endpoints, locator) {
            (Some(endpoints), Some(locator)) => {
                AppServiceEndpointSourceKind::StaticWithLocator { endpoints, locator }
            }
            (Some(endpoints), None) => AppServiceEndpointSourceKind::Static(endpoints),
            (None, Some(locator)) => AppServiceEndpointSourceKind::Locator(locator),
            (None, None) => {
                return Err(AppConfigDocumentError::new(
                    AppConfigDocumentErrorReason::InvalidServiceEndpointSource,
                ));
            }
        };

        Ok(Self {
            source,
            endpoint_selection,
        })
    }

    /// Returns the endpoint selection policy.
    pub const fn endpoint_selection(&self) -> AppServiceEndpointSelection {
        self.endpoint_selection
    }

    /// Returns static endpoints if this source is statically configured.
    pub const fn static_endpoints(&self) -> Option<&AppServiceStaticEndpoints> {
        match &self.source {
            AppServiceEndpointSourceKind::Static(endpoints)
            | AppServiceEndpointSourceKind::StaticWithLocator { endpoints, .. } => Some(endpoints),
            AppServiceEndpointSourceKind::Locator(_) => None,
        }
    }

    /// Returns locator metadata if this source is locator-backed.
    pub const fn locator(&self) -> Option<&AppServiceLocator> {
        match &self.source {
            AppServiceEndpointSourceKind::Static(_) => None,
            AppServiceEndpointSourceKind::StaticWithLocator { locator, .. }
            | AppServiceEndpointSourceKind::Locator(locator) => Some(locator),
        }
    }

    /// Returns the primary static endpoint, if available.
    pub fn primary_static_endpoint(&self) -> Option<&AppServiceEndpointUrl> {
        self.static_endpoints()
            .and_then(|endpoints| endpoints.endpoints().first())
    }

    /// Builds a static source from endpoints returned by a runtime resolver.
    pub fn from_located_endpoints(
        located_endpoints: AppServiceLocatedEndpoints,
        endpoint_selection: AppServiceEndpointSelection,
    ) -> Result<Self, AppServiceEndpointResolutionError> {
        let static_endpoints = AppServiceStaticEndpoints::new(
            located_endpoints.endpoints().to_vec(),
        )
        .map_err(|_| {
            AppServiceEndpointResolutionError::new(
                AppServiceEndpointResolutionErrorReason::InvalidEndpointSet,
            )
        })?;

        Ok(Self {
            source: AppServiceEndpointSourceKind::Static(static_endpoints),
            endpoint_selection,
        })
    }
}

/// Concrete endpoint source kind.
#[derive(Debug, Clone, PartialEq, Eq)]
enum AppServiceEndpointSourceKind {
    /// Static endpoint list from config.
    Static(AppServiceStaticEndpoints),
    /// Locator-backed endpoint source.
    Locator(AppServiceLocator),
    /// Locator-backed source with static fallback endpoints.
    StaticWithLocator {
        endpoints: AppServiceStaticEndpoints,
        locator: AppServiceLocator,
    },
}

impl AppServiceStaticEndpoints {
    /// Constructs a validated static endpoint set.
    pub fn new(endpoints: Vec<AppServiceEndpointUrl>) -> Result<Self, AppConfigDocumentError> {
        if endpoints.is_empty() || endpoints.len() > MAX_ENDPOINTS {
            return Err(AppConfigDocumentError::new(
                AppConfigDocumentErrorReason::InvalidServiceEndpointSource,
            ));
        }

        Ok(Self { endpoints })
    }

    /// Returns validated static endpoints in configured preference order.
    pub fn endpoints(&self) -> &[AppServiceEndpointUrl] {
        self.endpoints.as_slice()
    }
}

impl AppServiceLocatedEndpoints {
    /// Constructs a validated located endpoint set.
    pub fn new(
        endpoints: Vec<AppServiceEndpointUrl>,
    ) -> Result<Self, AppServiceEndpointResolutionError> {
        if endpoints.is_empty() || endpoints.len() > MAX_ENDPOINTS {
            return Err(AppServiceEndpointResolutionError::new(
                AppServiceEndpointResolutionErrorReason::InvalidEndpointSet,
            ));
        }

        Ok(Self { endpoints })
    }

    /// Returns located endpoints in resolver preference order.
    pub fn endpoints(&self) -> &[AppServiceEndpointUrl] {
        self.endpoints.as_slice()
    }
}

impl AppServiceEndpointResolutionError {
    /// Constructs a typed service-locator resolution error.
    pub const fn new(reason: AppServiceEndpointResolutionErrorReason) -> Self {
        Self { reason }
    }

    /// Returns the low-cardinality resolution failure reason.
    pub const fn reason(self) -> AppServiceEndpointResolutionErrorReason {
        self.reason
    }
}

impl AppServiceEndpointUrl {
    /// Constructs a validated endpoint URL.
    pub fn new(value: impl Into<String>) -> Result<Self, AppConfigDocumentError> {
        validate_secure_url(&value.into()).map(Self)
    }

    /// Returns the endpoint URL.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl std::fmt::Debug for AppServiceEndpointUrl {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_tuple("AppServiceEndpointUrl")
            .field(&"[REDACTED]")
            .finish()
    }
}

impl AppServiceEndpointSelection {
    /// Parses a stable endpoint-selection token.
    pub fn parse(value: &str) -> Result<Self, AppConfigDocumentError> {
        match value {
            "nearest_node" => Ok(Self::NearestNode),
            "round_robin" => Ok(Self::RoundRobin),
            "failover" => Ok(Self::Failover),
            _ => Err(AppConfigDocumentError::new(
                AppConfigDocumentErrorReason::InvalidEndpointSelection,
            )),
        }
    }

    /// Returns the stable endpoint-selection token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NearestNode => "nearest_node",
            Self::RoundRobin => "round_robin",
            Self::Failover => "failover",
        }
    }
}

#[cfg(test)]
mod tests;
