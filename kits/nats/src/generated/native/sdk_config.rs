// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/nats_sdk_config.proto. Do not edit.

/// Validated JetStream publisher configuration.
pub struct JetStreamPublisherConfig {
    enabled: bool,
    nats_url: String,
    credentials: JetStreamCredentials,
    stream_name: String,
    subject: String,
    publish_timeout: Duration,
    max_payload_bytes: usize,
    tls_policy: JetStreamTlsPolicy,
}

/// Validated JetStream pull-consumer configuration.
pub struct JetStreamConsumerConfig {
    enabled: bool,
    nats_url: String,
    stream_name: String,
    consumer_name: String,
    subject: String,
    operation_timeout: Duration,
    ack_timeout: Duration,
    max_deliver: i64,
    deliver_policy: DeliverPolicy,
    replay_policy: ReplayPolicy,
    inactive_threshold: Duration,
    num_replicas: usize,
    max_ack_pending: i64,
    credentials: JetStreamCredentials,
    tls_policy: JetStreamTlsPolicy,
}

/// TLS policy used to validate NATS connection URLs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum JetStreamTlsPolicy {
    /// Allow insecure connections for local development and explicit test environments.
    Disabled,
    /// Legacy spelling. Connections still require TLS to prevent downgrade.
    Optional,
    /// Reject non-TLS transport URLs.
    #[default]
    Required,
}

/// Credentials for typed NATS authentication.
pub enum JetStreamCredentials {
    /// Connect without explicit credentials.
    None,
    /// Authenticate with a NATS token.
    Token(SecretString),
    /// Authenticate using a TLS client certificate and its private signing key.
    MutualTls(JetStreamClientIdentity),
}

type JetStreamPublisherConfigNewSignature =
    fn(bool, &str, &str, &str, Duration, usize) -> Result<JetStreamPublisherConfig, JetStreamError>;
const _: JetStreamPublisherConfigNewSignature = JetStreamPublisherConfig::new;

const _: fn(
    JetStreamPublisherConfigInput<'_>,
    JetStreamCredentials,
) -> Result<JetStreamPublisherConfig, JetStreamError> =
    JetStreamPublisherConfig::new_with_credentials;

const _: fn(
    JetStreamPublisherConfigInput<'_>,
    JetStreamCredentials,
) -> Result<JetStreamPublisherConfig, JetStreamError> =
    JetStreamPublisherConfig::new_with_tls_policy;

const _: fn(&JetStreamPublisherConfig) -> &str = JetStreamPublisherConfig::nats_url;

const _: fn(&JetStreamPublisherConfig) -> &str = JetStreamPublisherConfig::stream_name;

const _: fn(&JetStreamPublisherConfig) -> &str = JetStreamPublisherConfig::subject;

impl JetStreamPublisherConfig {
    /// Returns whether the publisher is enabled.
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Returns the configured credentials.
    pub const fn credentials(&self) -> &JetStreamCredentials {
        &self.credentials
    }

    /// Returns this config with explicit credentials.
    pub fn with_credentials(mut self, credentials: JetStreamCredentials) -> Self {
        self.credentials = credentials;
        self
    }

    /// Returns the publish request and ack timeout.
    pub const fn publish_timeout(&self) -> Duration {
        self.publish_timeout
    }

    /// Returns the maximum allowed payload size.
    pub const fn max_payload_bytes(&self) -> usize {
        self.max_payload_bytes
    }

    /// Returns the configured TLS policy.
    pub const fn tls_policy(&self) -> JetStreamTlsPolicy {
        self.tls_policy
    }
}

const _: fn(
    JetStreamConsumerConfigInput<'_>,
    JetStreamCredentials,
) -> Result<JetStreamConsumerConfig, JetStreamError> =
    JetStreamConsumerConfig::new_with_credentials;

const _: fn(JetStreamConsumerConfigInput<'_>) -> Result<JetStreamConsumerConfig, JetStreamError> =
    JetStreamConsumerConfig::new;

const _: fn(&JetStreamConsumerConfig) -> &str = JetStreamConsumerConfig::nats_url;

const _: fn(&JetStreamConsumerConfig) -> &str = JetStreamConsumerConfig::stream_name;

const _: fn(&JetStreamConsumerConfig) -> &str = JetStreamConsumerConfig::consumer_name;

const _: fn(&JetStreamConsumerConfig) -> &str = JetStreamConsumerConfig::subject;

impl JetStreamConsumerConfig {
    /// Returns whether the consumer is enabled.
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Returns the metadata and pull-operation timeout.
    pub const fn operation_timeout(&self) -> Duration {
        self.operation_timeout
    }

    /// Returns the message acknowledgment timeout.
    pub const fn ack_timeout(&self) -> Duration {
        self.ack_timeout
    }

    /// Returns the configured maximum number of message redeliveries.
    pub const fn max_deliver(&self) -> i64 {
        self.max_deliver
    }

    /// Returns the configured consumer delivery policy.
    pub const fn deliver_policy(&self) -> DeliverPolicy {
        self.deliver_policy
    }

    /// Returns the configured consumer replay policy.
    pub const fn replay_policy(&self) -> ReplayPolicy {
        self.replay_policy
    }

    /// Returns the configured consumer inactivity threshold.
    pub const fn inactive_threshold(&self) -> Duration {
        self.inactive_threshold
    }

    /// Returns the configured number of consumer replicas.
    pub const fn num_replicas(&self) -> usize {
        self.num_replicas
    }

    /// Returns the configured credentials.
    pub const fn credentials(&self) -> &JetStreamCredentials {
        &self.credentials
    }

    /// Returns this config with explicit credentials.
    pub fn with_credentials(mut self, credentials: JetStreamCredentials) -> Self {
        self.credentials = credentials;
        self
    }

    /// Returns the max-ack-pending setting.
    pub const fn max_ack_pending(&self) -> i64 {
        self.max_ack_pending
    }

    /// Returns the configured TLS policy.
    pub const fn tls_policy(&self) -> JetStreamTlsPolicy {
        self.tls_policy
    }
}
