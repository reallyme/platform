// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Typesense connection configuration.

use std::time::Duration;

use secrecy::{ExposeSecret, SecretString};
use thiserror::Error;
use url::{Host, Url};

mod validation;

include!("../generated/native/sdk_typesense_config.rs");

impl TypesenseEndpoint {
    fn parse_impl(raw: impl Into<String>) -> Result<Self, TypesenseConfigError> {
        let value = raw.into();
        let trimmed = value.trim().trim_end_matches('/');

        if trimmed.is_empty() {
            return Err(TypesenseConfigError::Invalid {
                reason: TypesenseConfigErrorReason::EmptyEndpoint,
            });
        }

        let parsed = Url::parse(trimmed).map_err(|_| TypesenseConfigError::Invalid {
            reason: TypesenseConfigErrorReason::MalformedEndpoint,
        })?;

        if !parsed.username().is_empty() || parsed.password().is_some() {
            return Err(TypesenseConfigError::Invalid {
                reason: TypesenseConfigErrorReason::EndpointContainsUserInfo,
            });
        }

        if !(parsed.scheme() == "http" || parsed.scheme() == "https") {
            return Err(TypesenseConfigError::Invalid {
                reason: TypesenseConfigErrorReason::UnsupportedEndpointScheme,
            });
        }

        if parsed.host().is_none() {
            return Err(TypesenseConfigError::Invalid {
                reason: TypesenseConfigErrorReason::MalformedEndpoint,
            });
        }

        let local_endpoint = match parsed.host() {
            Some(Host::Ipv4(address)) => address.is_loopback(),
            Some(Host::Ipv6(address)) => address.is_loopback(),
            Some(Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
            None => false,
        };
        if parsed.scheme() == "http" && !local_endpoint {
            return Err(TypesenseConfigError::Invalid {
                reason: TypesenseConfigErrorReason::PlaintextEndpointNotLoopback,
            });
        }

        if parsed.path() != "/" || parsed.query().is_some() || parsed.fragment().is_some() {
            return Err(TypesenseConfigError::Invalid {
                reason: TypesenseConfigErrorReason::EndpointContainsPath,
            });
        }

        Ok(Self(trimmed.to_owned()))
    }
}

impl TypesenseConfig {
    /// Creates a config from already-validated parts.
    ///
    /// The first endpoint in the list is treated as the preferred primary.
    pub fn new(
        endpoint: TypesenseEndpoint,
        api_key: SecretString,
        request_timeout: Duration,
    ) -> Result<Self, TypesenseConfigError> {
        if api_key.expose_secret().is_empty() {
            return Err(TypesenseConfigError::Invalid {
                reason: TypesenseConfigErrorReason::EmptyApiKey,
            });
        }

        if request_timeout.is_zero() {
            return Err(TypesenseConfigError::Invalid {
                reason: TypesenseConfigErrorReason::ZeroRequestTimeout,
            });
        }

        Self::new_with_endpoints(vec![endpoint], api_key, request_timeout)
    }

    /// Creates a config from validated endpoints and request policy.
    pub fn new_with_endpoints(
        endpoints: Vec<TypesenseEndpoint>,
        api_key: SecretString,
        request_timeout: Duration,
    ) -> Result<Self, TypesenseConfigError> {
        if endpoints.is_empty() {
            return Err(TypesenseConfigError::Invalid {
                reason: TypesenseConfigErrorReason::EmptyEndpointList,
            });
        }

        if api_key.expose_secret().is_empty() {
            return Err(TypesenseConfigError::Invalid {
                reason: TypesenseConfigErrorReason::EmptyApiKey,
            });
        }

        if request_timeout.is_zero() {
            return Err(TypesenseConfigError::Invalid {
                reason: TypesenseConfigErrorReason::ZeroRequestTimeout,
            });
        }

        let config = Self {
            endpoints,
            endpoint_selection: TypesenseEndpointSelection::NearestNode,
            api_key,
            request_timeout,
            import_request_timeout: None,
            max_retries: 3,
            retry_initial_delay: Duration::from_millis(100),
            retry_max_delay: Duration::from_secs(2),
            retry_jitter_percent: 25,
            pool_idle_timeout: None,
            tcp_keepalive: None,
            http2_prior_knowledge: false,
            http2_adaptive_window: false,
            http2_keep_alive_interval: None,
            use_gzip: false,
        };
        config.validate()?;
        Ok(config)
    }

    /// Verifies all resource limits after fluent configuration changes.
    pub fn validate(&self) -> Result<(), TypesenseConfigError> {
        validation::validate_config(self)
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
