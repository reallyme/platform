// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_config_document_service_endpoint_locator.proto. Do not edit.

/// Tailscale Service locator selector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailscaleServiceLocator {
    service: String,
    tags: Vec<String>,
    port: Option<u16>,
    scheme: Option<AppServiceEndpointScheme>,
}

/// Validated service locator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppServiceLocator {
    /// Tailscale service locator.
    Tailscale(TailscaleServiceLocator),
}

/// Supported service-locator providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppServiceLocatorProvider {
    /// Tailscale Services MagicDNS.
    Tailscale,
}

/// Supported URL schemes for Tailscale Service endpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppServiceEndpointScheme {
    /// HTTPS over the tailnet.
    Https,
}

const _: fn(AppServiceLocatorDocument) -> Result<AppServiceLocator, AppConfigDocumentError> =
    AppServiceLocator::from_document;

const _: fn(&AppServiceLocator) -> AppServiceLocatorProvider = AppServiceLocator::provider;

const _: fn(&AppServiceLocator) -> Option<&TailscaleServiceLocator> = AppServiceLocator::tailscale;

impl AppServiceLocatorProvider {
    /// Returns the stable provider token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tailscale => "tailscale_service",
        }
    }
    pub(super) fn from_label(value: &str) -> Option<Self> {
        match value {
            "tailscale_service" => Some(Self::Tailscale),
            _ => None,
        }
    }
}

const _: fn(&TailscaleServiceLocator) -> &str = TailscaleServiceLocator::service;

const _: fn(&TailscaleServiceLocator) -> &[String] = TailscaleServiceLocator::tags;

const _: fn(&TailscaleServiceLocator) -> Option<u16> = TailscaleServiceLocator::port;

const _: fn(&TailscaleServiceLocator) -> Option<AppServiceEndpointScheme> =
    TailscaleServiceLocator::scheme;

impl AppServiceEndpointScheme {
    /// Returns the URL scheme token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Https => "https",
        }
    }
    pub(super) fn from_label(value: &str) -> Option<Self> {
        match value {
            "https" => Some(Self::Https),
            _ => None,
        }
    }
}
