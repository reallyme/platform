// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::error::HttpRoutePolicyError;
use super::validation::{
    MAX_HTTP_LISTENER_NAME_BYTES, MAX_HTTP_VISIBILITY_CLASS_BYTES, validate_symbolic_name,
};
use std::sync::{Arc, LazyLock};

static UNKNOWN_HTTP_LISTENER_NAME: LazyLock<HttpListenerName> =
    LazyLock::new(|| HttpListenerName(Arc::from("__unknown")));
static DEFAULT_HTTP_LISTENER_NAME: LazyLock<HttpListenerName> =
    LazyLock::new(|| HttpListenerName(Arc::from("http")));

include!("../../generated/native/sdk_http_visibility_name.rs");

impl HttpVisibilityClass {
    /// Creates a custom visibility class.
    pub fn new(value: impl Into<String>) -> Result<Self, HttpRoutePolicyError> {
        let value = value.into();
        validate_symbolic_name(value.as_str(), MAX_HTTP_VISIBILITY_CLASS_BYTES)
            .map_err(|reason| HttpRoutePolicyError::VisibilityClass { reason })?;
        Ok(Self(value))
    }

    /// Returns the validated class name.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl HttpRateLimitTierName {
    /// Creates a validated rate-limit tier name.
    pub fn new(value: impl Into<String>) -> Result<Self, HttpRoutePolicyError> {
        let value = value.into();
        validate_symbolic_name(value.as_str(), MAX_HTTP_VISIBILITY_CLASS_BYTES)
            .map_err(|reason| HttpRoutePolicyError::RateLimitTier { reason })?;
        Ok(Self(Arc::from(value)))
    }

    /// Returns the validated tier name.
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }

    pub(crate) fn clone_shared(&self) -> Arc<str> {
        Arc::clone(&self.0)
    }
}

impl HttpAuthPolicyName {
    /// Creates a validated auth policy name.
    pub fn new(value: impl Into<String>) -> Result<Self, HttpRoutePolicyError> {
        let value = value.into();
        validate_symbolic_name(value.as_str(), MAX_HTTP_VISIBILITY_CLASS_BYTES)
            .map_err(|reason| HttpRoutePolicyError::AuthPolicy { reason })?;
        Ok(Self(value))
    }

    /// Returns the validated auth policy name.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl HttpListenerName {
    /// Creates a validated listener name.
    pub fn new(value: impl Into<String>) -> Result<Self, HttpRoutePolicyError> {
        let value = value.into();

        validate_symbolic_name(value.as_str(), MAX_HTTP_LISTENER_NAME_BYTES)
            .map_err(|reason| HttpRoutePolicyError::ListenerName { reason })?;

        Ok(Self(Arc::from(value)))
    }

    pub(crate) fn unknown_ref() -> &'static Self {
        &UNKNOWN_HTTP_LISTENER_NAME
    }

    /// Returns the validated listener name.
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }

    pub(crate) fn clone_shared(&self) -> Arc<str> {
        Arc::clone(&self.0)
    }

    /// Returns the canonical default listener name used by HTTP server specs.
    pub(crate) fn http_default() -> Self {
        DEFAULT_HTTP_LISTENER_NAME.clone()
    }
}

impl HttpListenerIdentity {
    pub(crate) fn new(
        name: HttpListenerName,
        visibility: HttpListenerVisibility,
        local_socket_addr: Option<std::net::SocketAddr>,
    ) -> Self {
        Self {
            name,
            visibility,
            local_socket_addr,
        }
    }

    /// Returns the validated listener name.
    pub const fn name(&self) -> &HttpListenerName {
        &self.name
    }

    /// Returns the server-configured listener visibility.
    pub const fn visibility(&self) -> &HttpListenerVisibility {
        &self.visibility
    }

    /// Returns the raw local socket address for the listener, when available.
    ///
    /// Audit-sensitive apps use this host-supplied value to bind signed reports
    /// to the concrete server socket that accepted the request.
    pub const fn local_socket_addr(&self) -> Option<std::net::SocketAddr> {
        self.local_socket_addr
    }
}
