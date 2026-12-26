// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Validated service locator selectors and schemes.

use super::validation::validate_identifier;
use super::{
    AppConfigDocumentError, AppConfigDocumentErrorReason, AppServiceLocatorDocument,
    MAX_LOCATOR_TAGS,
};

include!("../../../generated/native/sdk_config_document_service_endpoint_locator.rs");

impl AppServiceLocator {
    /// Builds a validated service locator from a raw config document.
    pub fn from_document(
        document: AppServiceLocatorDocument,
    ) -> Result<Self, AppConfigDocumentError> {
        // Older configuration documents used the short provider name.
        let provider = match document.mode.as_str() {
            "tailscale" => Some(AppServiceLocatorProvider::Tailscale),
            mode => AppServiceLocatorProvider::from_label(mode),
        };
        match provider {
            Some(AppServiceLocatorProvider::Tailscale) => Ok(Self::Tailscale(
                TailscaleServiceLocator::from_document(document)?,
            )),
            None => Err(AppConfigDocumentError::new(
                AppConfigDocumentErrorReason::InvalidLocatorMode,
            )),
        }
    }

    /// Returns the locator provider token.
    pub const fn provider(&self) -> AppServiceLocatorProvider {
        match self {
            Self::Tailscale(_) => AppServiceLocatorProvider::Tailscale,
        }
    }

    /// Returns Tailscale locator metadata when applicable.
    pub const fn tailscale(&self) -> Option<&TailscaleServiceLocator> {
        match self {
            Self::Tailscale(locator) => Some(locator),
        }
    }
}

impl TailscaleServiceLocator {
    fn from_document(document: AppServiceLocatorDocument) -> Result<Self, AppConfigDocumentError> {
        validate_identifier(document.service.as_str())?;
        if document.tags.len() > MAX_LOCATOR_TAGS {
            return Err(AppConfigDocumentError::new(
                AppConfigDocumentErrorReason::InvalidLocatorTag,
            ));
        }
        for tag in &document.tags {
            validate_identifier(tag.as_str())?;
        }
        let scheme = document
            .scheme
            .as_deref()
            .map(AppServiceEndpointScheme::parse)
            .transpose()?;
        if document.port == Some(0) {
            return Err(AppConfigDocumentError::new(
                AppConfigDocumentErrorReason::InvalidServiceEndpointSource,
            ));
        }

        Ok(Self {
            service: document.service,
            tags: document.tags,
            port: document.port,
            scheme,
        })
    }

    /// Returns the Tailscale Service token.
    pub fn service(&self) -> &str {
        self.service.as_str()
    }

    /// Returns configured Tailscale Service metadata tags.
    pub fn tags(&self) -> &[String] {
        self.tags.as_slice()
    }

    /// Returns the configured endpoint port, if present.
    pub const fn port(&self) -> Option<u16> {
        self.port
    }

    /// Returns the configured endpoint scheme, if present.
    pub const fn scheme(&self) -> Option<AppServiceEndpointScheme> {
        self.scheme
    }
}

impl AppServiceEndpointScheme {
    fn parse(value: &str) -> Result<Self, AppConfigDocumentError> {
        Self::from_label(value).ok_or_else(|| {
            AppConfigDocumentError::new(AppConfigDocumentErrorReason::InvalidServiceEndpointSource)
        })
    }
}
