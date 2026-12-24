// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/nats_sdk_publisher.proto. Do not edit.

/// Stable JetStream publish acknowledgment details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JetStreamPublishAck {
    stream_name: String,
    sequence: u64,
    duplicate: bool,
}

/// Shared JetStream publisher with ack handling and payload limits.
#[derive(Clone)]
pub struct JetStreamPublisher<B = ContextPublisherBackend>
where
    B: JetStreamPublisherBackend,
{
    config: Arc<JetStreamPublisherConfig>,
    backend: B,
}

/// Internal JetStream context-backed publisher with stream max-size caching.
#[derive(Clone)]
pub struct ContextPublisherBackend {
    context: async_nats::jetstream::Context,
    max_message_sizes: Arc<tokio::sync::RwLock<std::collections::HashMap<String, Option<usize>>>>,
}

/// Backend abstraction used by the shared JetStream publisher.
#[allow(async_fn_in_trait)]
pub trait JetStreamPublisherBackend: Send + Sync {
    /// Validates that the backend can reach the configured stream.
    async fn validate_startup(
        &self,
        config: &JetStreamPublisherConfig,
    ) -> Result<(), JetStreamError>;
    /// Publishes bytes and waits for a JetStream publish acknowledgment.
    async fn publish(
        &self,
        config: &JetStreamPublisherConfig,
        payload: Bytes,
        message_id: Option<String>,
    ) -> Result<JetStreamPublishAck, JetStreamError>;
}

const _: fn(&str, u64, bool) -> Result<JetStreamPublishAck, JetStreamError> =
    JetStreamPublishAck::new;

const _: fn(&JetStreamPublishAck) -> &str = JetStreamPublishAck::stream_name;

impl JetStreamPublishAck {
    /// Returns the acknowledged stream sequence.
    pub const fn sequence(&self) -> u64 {
        self.sequence
    }

    /// Returns whether JetStream marked the publish as a duplicate.
    pub const fn duplicate(&self) -> bool {
        self.duplicate
    }
}

impl JetStreamPublisher<ContextPublisherBackend> {
    /// Connects a publisher-backed JetStream context using the provided config.
    pub async fn connect(config: JetStreamPublisherConfig) -> Result<Self, JetStreamError> {
        Self::connect_impl(config).await
    }

    /// Constructs a publisher from an existing NATS client and validated config.
    ///
    /// `publish_timeout` is used for both the client request timeout and the public publish
    /// operation timeout, so stalled publish requests are bounded by one explicit budget.
    pub fn from_client(client: async_nats::Client, config: JetStreamPublisherConfig) -> Self {
        Self::from_client_impl(client, config)
    }
}

impl<B> JetStreamPublisher<B>
where
    B: JetStreamPublisherBackend,
{
    /// Constructs a publisher from a validated config and custom backend.
    pub fn new_with_backend(config: JetStreamPublisherConfig, backend: B) -> Self {
        Self::new_with_backend_impl(config, backend)
    }

    /// Returns the validated config.
    pub fn config(&self) -> &JetStreamPublisherConfig {
        self.config_impl()
    }

    /// Validates startup access to the configured stream.
    pub async fn validate_startup(&self) -> Result<(), JetStreamError> {
        self.validate_startup_impl().await
    }

    /// Publishes a protobuf or other binary payload and waits for publish ack.
    pub async fn publish_bytes(
        &self,
        payload: impl Into<Bytes>,
        message_id: Option<&str>,
    ) -> Result<JetStreamPublishAck, JetStreamError> {
        self.publish_bytes_impl(payload, message_id).await
    }

    /// Publishes bytes using a deterministic message id derived from the
    /// configured subject and payload, enabling JetStream publish dedupe.
    pub async fn publish_bytes_deduplicated(
        &self,
        payload: impl Into<Bytes>,
    ) -> Result<JetStreamPublishAck, JetStreamError> {
        self.publish_bytes_deduplicated_impl(payload).await
    }
}
