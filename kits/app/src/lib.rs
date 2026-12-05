// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]
#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used))]

//! Host-neutral app conventions for ReallyMe app crates.
//!
//! `reallyme-app-kit` defines reusable contracts that app cores and adapters can
//! share without depending on a particular host runtime. It must not bind
//! listeners, own process lifecycle, initialize tracing, or mount routes.

pub mod adapters;
pub mod app;
/// Protobuf application metadata and error classification contracts.
pub mod app_contract;
pub mod auth;
pub mod config;
pub mod contract;
pub mod descriptor;
pub mod error;
#[cfg(feature = "http-contract")]
#[allow(missing_docs)]
mod generated;
#[allow(missing_docs)]
#[path = "generated/app/mod.rs"]
mod generated_app;
#[cfg(feature = "mcp-contract")]
#[allow(missing_docs)]
#[path = "generated/mcp/mod.rs"]
mod generated_mcp;
pub mod health;
#[cfg(feature = "http-contract")]
/// Generated wire models shared by native and edge HTTP adapters.
pub mod http_contract;
pub mod lifecycle;
#[cfg(feature = "mcp-contract")]
/// Generated OAuth wire models for MCP HTTP resources.
pub mod mcp_contract;
pub mod metadata;
pub mod metrics;
mod name_validator;
pub mod ports;
pub mod registration;
mod wire_contract;

#[cfg(feature = "native-http")]
pub use adapters::{
    BoundedHttpsClient, BoundedHttpsRequest, BoundedHttpsResponse, CapturedResponseHeader,
    HttpsDispatchOutcome, HttpsExchangeLimits, HttpsMethod, HttpsOrigin, HttpsTransportError,
    HttpsTransportErrorReason,
};
pub use adapters::{
    ConnectAdapterConventions, ConnectCodeGenerationWorkflow, ConnectJsonCompatibilityPolicy,
    ConnectProtocolEncoding, ConnectPublicEncodingPolicy, ConnectSchemaSource,
    GrpcAdapterConventions, HttpAdapterConventions, ServerAdapterConventions,
    WorkersAdapterConventions,
};
pub use app::{StandardAppContext, StandardAppCore, StandardAppState};
pub use auth::{AppCapability, AppCapabilityName, AppPermission, AppPermissionName};
pub use config::{
    AppBaseUrl, AppConfig, AppConfigDocumentError, AppConfigDocumentErrorReason,
    AppConfigDocumentField, AppConfigFormat, AppConfigParseError, AppConfigParseErrorReason,
    AppConfigProfile, AppConfigSource, AppCookieConfig, AppCookieDomain, AppCookieSameSitePolicy,
    AppCorsConfig, AppDownstreamBaseUrl, AppDownstreamConfig, AppDownstreamEndpointConfig,
    AppJsoncConfigDocument, AppServiceEndpointResolutionError,
    AppServiceEndpointResolutionErrorReason, AppServiceEndpointResolver, AppServiceEndpointScheme,
    AppServiceEndpointSelection, AppServiceEndpointSource, AppServiceEndpointSourceDocument,
    AppServiceEndpointUrl, AppServiceLocatedEndpoints, AppServiceLocator,
    AppServiceLocatorDocument, AppServiceLocatorProvider, AppServiceStaticEndpoints,
    NoAppCustomConfig, TailscaleServiceLocator, parse_app_jsonc_config_document,
    parse_jsonc_config, strip_jsonc_comments,
};
pub use contract::{
    AppContractDescriptor, AppContractName, AppContractService, AppDependencyBinding,
    AppDependencyBindingKey, AppDependencyBindingMode, AppDependencyBindingTarget,
    AppHttpDtoConvention, AppHttpRouteContract,
};
pub use descriptor::{AppDescriptor, AppDescriptorSpec};
pub use error::{
    AppErrorCategory, AppErrorCode, AppErrorContract, AppErrorRetryDisposition, AppKitError,
    AppKitErrorReason, AppKitField,
};
pub use health::{
    AppHealthContribution, AppHealthContributor, AppHealthFuture, AppHealthStatus,
    ready_app_health_contribution,
};
pub use lifecycle::{
    AppBackgroundTask, AppBackgroundTaskDescriptor, AppBackgroundTaskFuture, AppCleanupFuture,
    AppCleanupHook, AppCleanupHookDescriptor, AppLifecycleError, AppLifecycleErrorKind,
    AppLifecycleName, AppStartupCheck, AppStartupCheckDescriptor, AppStartupCheckFuture,
    AppTaskShutdown,
};
pub use metadata::{AppMetadata, AppName, AppVersion};
pub use metrics::{
    AppMetricName, AppMetricNamespace, record_app_metric_counter, record_app_metric_counter_by_name,
};
pub use ports::{
    AppAdapterKind, AppDownstreamPortDescriptor, AppPortDescriptor, AppPortError, AppPortErrorKind,
    AppPortHealth, AppPortName, AppPortRetryPolicy, AppPortTimeout, AppPortTimeoutError,
};
pub use registration::{AppDependency, AppRegistration};
