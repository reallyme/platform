// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_config_document_downstream.proto. Do not edit.

/// Standard downstream endpoint collection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDownstreamConfig {
    endpoints: BTreeMap<AppPortName, AppDownstreamEndpointConfig>,
}

/// Standard downstream endpoint config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDownstreamEndpointConfig {
    source: AppServiceEndpointSource,
}

const _: fn(&AppDownstreamConfig) -> &BTreeMap<AppPortName, AppDownstreamEndpointConfig> =
    AppDownstreamConfig::endpoints;

const _: fn(&AppDownstreamEndpointConfig) -> &AppServiceEndpointSource =
    AppDownstreamEndpointConfig::source;

const _: fn(&AppDownstreamEndpointConfig) -> Option<AppDownstreamBaseUrl> =
    AppDownstreamEndpointConfig::base_url;

const _: fn(&AppDownstreamEndpointConfig) -> Option<&[AppServiceEndpointUrl]> =
    AppDownstreamEndpointConfig::endpoints;

const _: fn(&AppDownstreamEndpointConfig) -> AppServiceEndpointSelection =
    AppDownstreamEndpointConfig::endpoint_selection;

const _: fn(&AppDownstreamEndpointConfig) -> Option<&AppServiceLocator> =
    AppDownstreamEndpointConfig::locator;
