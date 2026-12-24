// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_authn_mcp_oauth.proto. Do not edit.

/// OAuth resource configuration uses a confidential Authn introspection client.
pub struct McpOAuthConfig {
    /// Canonical MCP URL advertised to clients and required as token audience.
    pub resource: Url,
    /// Canonical HTTPS issuer origin without a path or trailing slash.
    pub issuer: String,
    /// Required OAuth scope for this MCP surface.
    pub scope: String,
    /// Authn introspection client identifier.
    pub client_id: String,
    /// Authn introspection client secret.
    pub client_secret: SecretString,
}

/// Configuration failures contain no input or credential data.
#[derive(Debug, Error)]
#[error("Invalid MCP OAuth resource configuration ({reason:?})")]
pub struct McpOAuthConfigError {
    reason: ConfigReason,
}

/// Subject authenticated by the MCP resource middleware for the current request.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct McpOAuthSubject {
    subject: Zeroizing<String>,
    scopes: Zeroizing<String>,
}

const _: fn(&McpOAuthSubject) -> &str = McpOAuthSubject::as_str;

const _: fn(&McpOAuthSubject, &str) -> bool = McpOAuthSubject::has_scope;

const _: fn(McpOAuthConfig) -> Result<McpOAuth, McpOAuthConfigError> = McpOAuth::new;

const _: fn(McpOAuthConfig, rustls::RootCertStore) -> Result<McpOAuth, McpOAuthConfigError> =
    McpOAuth::with_private_roots;

const _: fn(McpOAuth, &str) -> Result<McpOAuth, McpOAuthConfigError> =
    McpOAuth::with_operation_scope;
