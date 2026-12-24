// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/typesense_sdk_typesense_connector.proto. Do not edit.

/// Owns the configured HTTP client used to talk to Typesense.
#[derive(Clone)]
pub struct TypesenseConnector {
    client: TypesenseClient,
}

/// Connector construction failure.
#[derive(Debug, Error)]
pub enum ConnectorBuildError {
    /// A connector could not be built from the supplied config.
    #[error("invalid typesense connector configuration")]
    Invalid {
        /// Stable machine-readable reason.
        reason: ConnectorBuildErrorReason,
    },
}

/// Stable connector construction failure reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectorBuildErrorReason {
    /// A resource limit was invalid after configuration changes.
    InvalidRequestPolicy,
    /// The API key could not be represented as a safe HTTP header.
    InvalidApiKeyHeader,
    /// The reqwest client builder failed.
    HttpClientBuildFailed,
}

const _: fn(TypesenseConfig) -> Result<TypesenseConnector, ConnectorBuildError> =
    TypesenseConnector::connect;

const _: fn(
    TypesenseConfig,
    rustls::RootCertStore,
) -> Result<TypesenseConnector, ConnectorBuildError> =
    TypesenseConnector::connect_with_custom_tls_roots;

impl TypesenseConnector {
    /// Returns the underlying Typesense client.
    #[must_use]
    pub const fn client(&self) -> &TypesenseClient {
        &self.client
    }

    /// Verifies that a configured Typesense node reports itself ready.
    pub async fn health_check(&self) -> TypesenseResult<()> {
        self.health_check_impl().await
    }

    /// Returns bounded, non-sensitive readiness state from Typesense.
    pub async fn health_report(&self) -> TypesenseResult<TypesenseHealthReport> {
        self.health_report_impl().await
    }
}
