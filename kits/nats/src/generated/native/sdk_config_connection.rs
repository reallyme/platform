// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/nats_sdk_config_connection.proto. Do not edit.

/// Connects a core NATS client for JetStream use.
pub async fn connect_client(nats_url: &str) -> Result<async_nats::Client, JetStreamError> {
    connect_client_impl(nats_url).await
}

/// Connects a core NATS client for JetStream use with explicit credentials.
pub async fn connect_with_credentials(
    nats_url: &str,
    tls_policy: JetStreamTlsPolicy,
    credentials: &JetStreamCredentials,
) -> Result<async_nats::Client, JetStreamError> {
    connect_with_credentials_impl(nats_url, tls_policy, credentials).await
}

/// Connects with credentials while trusting only the supplied certificate roots.
///
/// The custom roots are not combined with host or bundled public roots.
pub async fn connect_with_credentials_and_custom_tls_roots(
    nats_url: &str,
    tls_policy: JetStreamTlsPolicy,
    credentials: &JetStreamCredentials,
    roots: rustls::RootCertStore,
) -> Result<async_nats::Client, JetStreamError> {
    connect_with_credentials_and_custom_tls_roots_impl(nats_url, tls_policy, credentials, roots)
        .await
}

/// Connects a core NATS client for JetStream use with explicit credentials.
///
/// This name is kept for backwards compatibility.
pub async fn connect_client_with_credentials(
    nats_url: &str,
    tls_policy: JetStreamTlsPolicy,
    credentials: &JetStreamCredentials,
) -> Result<async_nats::Client, JetStreamError> {
    connect_client_with_credentials_impl(nats_url, tls_policy, credentials).await
}

const _: fn(async_nats::Client, Duration, Duration) -> async_nats::jetstream::Context =
    self::create_context;
