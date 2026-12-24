// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/nats_sdk_consumer.proto. Do not edit.

/// Reusable JetStream delivery metadata extracted from the server ack subject.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct JetStreamDeliveryInfo {
    stream_sequence: Option<u64>,
    consumer_sequence: Option<u64>,
    pending: Option<u64>,
}

/// Generic consumed JetStream delivery with ack/nak/term helpers.
pub struct JetStreamDelivery {
    subject: String,
    payload: Bytes,
    headers: Option<async_nats::HeaderMap>,
    info: JetStreamDeliveryInfo,
    acker: JetStreamDeliveryAcker,
}

/// Shared JetStream pull-consumer with reusable message helpers.
pub struct JetStreamPullConsumer<B = ContextConsumerBackend>
where
    B: JetStreamConsumerBackend,
{
    config: JetStreamConsumerConfig,
    backend: B,
}

/// Supported JetStream acknowledgment dispositions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JetStreamAckDisposition {
    /// Positively acknowledge successful handling.
    Ack,
    /// Negative-acknowledge for later retry.
    Nak,
    /// Terminate further redelivery attempts.
    Term,
    /// Extend the broker's acknowledgment deadline while work continues.
    Progress,
}

/// Stream of JetStream deliveries produced by a bounded pull request.
pub type JetStreamDeliveryStream = BoxStream<'static, Result<JetStreamDelivery, JetStreamError>>;

/// Backend abstraction used by the shared JetStream pull-consumer.
#[allow(async_fn_in_trait)]
pub trait JetStreamConsumerBackend: Send + Sync {
    /// Validates that the backend can reach the configured stream and consumer.
    async fn validate_startup(
        &self,
        config: &JetStreamConsumerConfig,
    ) -> Result<(), JetStreamError>;
    /// Pulls up to `max_messages` deliveries.
    async fn pull(
        &self,
        config: &JetStreamConsumerConfig,
        max_messages: usize,
        expires: Duration,
    ) -> Result<JetStreamDeliveryStream, JetStreamError>;
}

type JetStreamDeliveryInfoNewSignature =
    fn(Option<u64>, Option<u64>, Option<u64>) -> JetStreamDeliveryInfo;
const _: JetStreamDeliveryInfoNewSignature = JetStreamDeliveryInfo::new;

impl JetStreamDeliveryInfo {
    /// Returns the JetStream stream sequence when available.
    pub const fn stream_sequence(&self) -> Option<u64> {
        self.stream_sequence
    }

    /// Returns the JetStream consumer sequence when available.
    pub const fn consumer_sequence(&self) -> Option<u64> {
        self.consumer_sequence
    }

    /// Returns the remaining pending message count when available.
    pub const fn pending(&self) -> Option<u64> {
        self.pending
    }
}

const _: fn(&JetStreamDelivery) -> &str = JetStreamDelivery::subject;

const _: fn(&JetStreamDelivery) -> &[u8] = JetStreamDelivery::payload;

const _: fn(&JetStreamDelivery) -> Option<&async_nats::HeaderMap> = JetStreamDelivery::headers;

impl JetStreamDelivery {
    /// Returns parsed JetStream delivery metadata.
    pub const fn info(&self) -> JetStreamDeliveryInfo {
        self.info
    }

    /// Sends an explicit positive acknowledgment.
    pub async fn ack(&self) -> Result<(), JetStreamError> {
        self.ack_impl().await
    }

    /// Sends a positive acknowledgment and waits for server confirmation.
    pub async fn ack_confirmed(&self) -> Result<(), JetStreamError> {
        self.ack_confirmed_impl().await
    }

    /// Sends a negative acknowledgment without an explicit delay override.
    pub async fn nak(&self) -> Result<(), JetStreamError> {
        self.nak_impl().await
    }

    /// Sends a negative acknowledgment with an explicit redelivery delay.
    pub async fn nak_with_delay(&self, delay: Duration) -> Result<(), JetStreamError> {
        self.nak_with_delay_impl(delay).await
    }

    /// Terminates further redelivery attempts.
    pub async fn term(&self) -> Result<(), JetStreamError> {
        self.term_impl().await
    }

    /// Extends the broker acknowledgment deadline for a long-running handler.
    ///
    /// Callers must send progress before each `ack_wait` interval elapses;
    /// this operation does not acknowledge or terminate the delivery.
    pub async fn in_progress(&self) -> Result<(), JetStreamError> {
        self.in_progress_impl().await
    }
}

impl JetStreamPullConsumer<ContextConsumerBackend> {
    /// Connects a consumer-backed JetStream context using the provided config.
    pub async fn connect(config: JetStreamConsumerConfig) -> Result<Self, JetStreamError> {
        Self::connect_impl(config).await
    }

    /// Constructs a consumer from an existing NATS client and validated config.
    ///
    /// `ack_timeout` is used both by the JetStream context and the explicit per-delivery
    /// ack timeout so stalled broker responses are fenced twice in the same timeout budget.
    pub fn from_client(client: async_nats::Client, config: JetStreamConsumerConfig) -> Self {
        Self::from_client_impl(client, config)
    }
}

impl<B> JetStreamPullConsumer<B>
where
    B: JetStreamConsumerBackend,
{
    /// Constructs a consumer from a validated config and a backend implementation.
    pub fn new_with_backend(config: JetStreamConsumerConfig, backend: B) -> Self {
        Self::new_with_backend_impl(config, backend)
    }

    /// Returns the validated config.
    pub const fn config(&self) -> &JetStreamConsumerConfig {
        &self.config
    }

    /// Validates startup access to the configured stream and consumer.
    pub async fn validate_startup(&self) -> Result<(), JetStreamError> {
        self.validate_startup_impl().await
    }

    /// Pulls a bounded batch of deliveries.
    pub async fn pull(
        &self,
        max_messages: usize,
        expires: Duration,
    ) -> Result<JetStreamDeliveryStream, JetStreamError> {
        self.pull_impl(max_messages, expires).await
    }
}
