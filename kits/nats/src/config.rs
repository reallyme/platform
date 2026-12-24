// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use async_nats::jetstream::consumer::{DeliverPolicy, ReplayPolicy};
use secrecy::SecretString;

use crate::error::JetStreamError;

mod client_identity;
mod connection;
mod validation;

pub use connection::{
    connect_client, connect_client_with_credentials, connect_with_credentials,
    connect_with_credentials_and_custom_tls_roots, create_context,
};
use validation::{
    redact_nats_url, validate_component, validate_filter_subject, validate_nats_url,
    validate_publish_subject,
};

pub use client_identity::JetStreamClientIdentity;

const MAX_NATS_URL_BYTES: usize = 2_048;
const MAX_STREAM_NAME_BYTES: usize = 255;
const MAX_CONSUMER_NAME_BYTES: usize = 255;
const MAX_SUBJECT_BYTES: usize = 255;
const MAX_PUBLISH_TIMEOUT: Duration = Duration::from_secs(60);
const MAX_PUBLISH_PAYLOAD_BYTES: usize = 16 * 1024 * 1024;
const MAX_CONSUMER_OPERATION_TIMEOUT: Duration = Duration::from_secs(60);
const MAX_CONSUMER_ACK_WAIT: Duration = Duration::from_secs(3_600);

include!("generated/native/sdk_config.rs");

impl std::fmt::Debug for JetStreamCredentials {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::None => formatter
                .debug_struct("JetStreamCredentials")
                .field("kind", &"none")
                .finish(),
            Self::Token(_) => formatter
                .debug_struct("JetStreamCredentials")
                .field("kind", &"redacted")
                .finish(),
            Self::MutualTls(_) => formatter
                .debug_struct("JetStreamCredentials")
                .field("kind", &"mutual_tls")
                .finish(),
        }
    }
}

include!("generated/native/jet_stream_publisher_config_input.rs");

impl std::fmt::Debug for JetStreamPublisherConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("JetStreamPublisherConfig")
            .field("enabled", &self.enabled)
            .field("nats_url", &redact_nats_url(self.nats_url.as_str()))
            .field("stream_name", &self.stream_name)
            .field("subject", &self.subject)
            .field("publish_timeout", &self.publish_timeout)
            .field("max_payload_bytes", &self.max_payload_bytes)
            .field("tls_policy", &self.tls_policy)
            .finish()
    }
}

impl JetStreamPublisherConfig {
    /// Constructs validated publisher configuration.
    pub fn new(
        enabled: bool,
        nats_url: &str,
        stream_name: &str,
        subject: &str,
        publish_timeout: Duration,
        max_payload_bytes: usize,
    ) -> Result<Self, JetStreamError> {
        Self::new_with_credentials(
            JetStreamPublisherConfigInput {
                enabled,
                nats_url,
                stream_name,
                subject,
                publish_timeout,
                max_payload_bytes,
                tls_policy: JetStreamTlsPolicy::derive_from_url(nats_url)?,
            },
            JetStreamCredentials::None,
        )
    }

    /// Constructs validated publisher configuration with explicit TLS policy and credentials.
    pub fn new_with_credentials(
        input: JetStreamPublisherConfigInput<'_>,
        credentials: JetStreamCredentials,
    ) -> Result<Self, JetStreamError> {
        Self::new_with_tls_policy(input, credentials)
    }

    /// Constructs validated publisher configuration with explicit TLS policy.
    pub fn new_with_tls_policy(
        input: JetStreamPublisherConfigInput<'_>,
        credentials: JetStreamCredentials,
    ) -> Result<Self, JetStreamError> {
        let config = Self {
            enabled: input.enabled,
            nats_url: validate_nats_url(input.nats_url, input.enabled, input.tls_policy)?,
            stream_name: validate_component(
                input.stream_name,
                MAX_STREAM_NAME_BYTES,
                input.enabled,
            )?,
            subject: validate_publish_subject(input.subject, MAX_SUBJECT_BYTES, input.enabled)?,
            credentials,
            publish_timeout: input.publish_timeout,
            max_payload_bytes: input.max_payload_bytes,
            tls_policy: input.tls_policy,
        };

        config.validate()?;
        Ok(config)
    }

    /// Returns the NATS server URL.
    pub fn nats_url(&self) -> &str {
        self.nats_url.as_str()
    }

    /// Returns the configured target stream name.
    pub fn stream_name(&self) -> &str {
        self.stream_name.as_str()
    }

    /// Returns the configured publish subject.
    pub fn subject(&self) -> &str {
        self.subject.as_str()
    }

    fn validate(&self) -> Result<(), JetStreamError> {
        if !self.enabled {
            return Ok(());
        }

        if self.publish_timeout.is_zero()
            || self.publish_timeout > MAX_PUBLISH_TIMEOUT
            || self.max_payload_bytes == 0
            || self.max_payload_bytes > MAX_PUBLISH_PAYLOAD_BYTES
        {
            return Err(JetStreamError::InvalidConfiguration);
        }

        Ok(())
    }
}

include!("generated/native/jet_stream_consumer_config_input.rs");

impl std::fmt::Debug for JetStreamConsumerConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("JetStreamConsumerConfig")
            .field("enabled", &self.enabled)
            .field("nats_url", &redact_nats_url(self.nats_url.as_str()))
            .field("stream_name", &self.stream_name)
            .field("consumer_name", &self.consumer_name)
            .field("subject", &self.subject)
            .field("operation_timeout", &self.operation_timeout)
            .field("ack_timeout", &self.ack_timeout)
            .field("max_deliver", &self.max_deliver)
            .field("deliver_policy", &self.deliver_policy)
            .field("replay_policy", &self.replay_policy)
            .field("inactive_threshold", &self.inactive_threshold)
            .field("num_replicas", &self.num_replicas)
            .field("max_ack_pending", &self.max_ack_pending)
            .field("tls_policy", &self.tls_policy)
            .finish()
    }
}

impl JetStreamConsumerConfig {
    /// Constructs validated pull-consumer configuration with explicit credentials.
    pub fn new_with_credentials(
        input: JetStreamConsumerConfigInput<'_>,
        credentials: JetStreamCredentials,
    ) -> Result<Self, JetStreamError> {
        Self::new(input).map(|config| config.with_credentials(credentials))
    }

    /// Constructs validated pull-consumer configuration.
    pub fn new(input: JetStreamConsumerConfigInput<'_>) -> Result<Self, JetStreamError> {
        let config = Self {
            enabled: input.enabled,
            nats_url: validate_nats_url(input.nats_url, input.enabled, input.tls_policy)?,
            stream_name: validate_component(
                input.stream_name,
                MAX_STREAM_NAME_BYTES,
                input.enabled,
            )?,
            consumer_name: validate_component(
                input.consumer_name,
                MAX_CONSUMER_NAME_BYTES,
                input.enabled,
            )?,
            subject: validate_filter_subject(input.subject, MAX_SUBJECT_BYTES, input.enabled)?,
            operation_timeout: input.operation_timeout,
            ack_timeout: input.ack_timeout,
            max_deliver: input.max_deliver,
            deliver_policy: input.deliver_policy,
            replay_policy: input.replay_policy,
            inactive_threshold: input.inactive_threshold,
            num_replicas: input.num_replicas,
            max_ack_pending: input.max_ack_pending,
            credentials: JetStreamCredentials::None,
            tls_policy: input.tls_policy,
        };

        config.validate()?;
        Ok(config)
    }

    /// Returns the NATS server URL.
    pub fn nats_url(&self) -> &str {
        self.nats_url.as_str()
    }

    /// Returns the configured source stream name.
    pub fn stream_name(&self) -> &str {
        self.stream_name.as_str()
    }

    /// Returns the durable consumer name.
    pub fn consumer_name(&self) -> &str {
        self.consumer_name.as_str()
    }

    /// Returns the filter subject.
    pub fn subject(&self) -> &str {
        self.subject.as_str()
    }

    fn validate(&self) -> Result<(), JetStreamError> {
        if !self.enabled {
            return Ok(());
        }

        if self.operation_timeout.is_zero()
            || self.operation_timeout > MAX_CONSUMER_OPERATION_TIMEOUT
            || self.ack_timeout.is_zero()
            || self.ack_timeout > MAX_CONSUMER_ACK_WAIT
            || self.inactive_threshold.is_zero()
            || self.max_deliver <= 0
            || self.max_ack_pending == 0
            || self.max_ack_pending < -1
            || self.num_replicas == 0
        {
            return Err(JetStreamError::InvalidConfiguration);
        }

        Ok(())
    }
}

#[cfg(test)]
#[path = "config/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "config/mutual_tls_tests.rs"]
mod mutual_tls_tests;
