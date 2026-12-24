// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_authn_credentials.proto. Do not edit.

/// Generic bearer-token credentials.
pub struct BearerToken(SecretString);

/// Generic API-key credentials.
pub struct ApiKey(SecretString);

/// Generic service-token credentials.
pub struct ServiceToken(SecretString);

/// Generic authentication credentials accepted by infrastructure adapters.
///
/// This enum intentionally models only credential *shapes*. It does not
/// implement JWT validation, user-database lookup, or product-specific token
/// semantics.
pub enum Credentials {
    /// Explicit anonymous request.
    Anonymous,
    /// Generic bearer token.
    BearerToken(BearerToken),
    /// Generic API key.
    ApiKey(ApiKey),
    /// Generic service token.
    ServiceToken(ServiceToken),
}

const _: fn(&BearerToken) -> &str = BearerToken::expose_secret;

const _: fn(&BearerToken, &str) -> bool = BearerToken::constant_time_eq;

const _: fn(&ApiKey) -> &str = ApiKey::expose_secret;

const _: fn(&ApiKey, &str) -> bool = ApiKey::constant_time_eq;

const _: fn(&ServiceToken) -> &str = ServiceToken::expose_secret;

const _: fn(&ServiceToken, &str) -> bool = ServiceToken::constant_time_eq;
