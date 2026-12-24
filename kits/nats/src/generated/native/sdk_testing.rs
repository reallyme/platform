// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/nats_sdk_testing.proto. Do not edit.

/// Recorded fake publish invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakePublishCall {
    /// Recorded target subject.
    pub subject: String,
    /// Recorded expected stream name.
    pub stream_name: String,
    /// Recorded optional message identifier.
    pub message_id: Option<String>,
    /// Recorded payload bytes.
    pub payload: Bytes,
}

/// Fake publisher backend for tests.
#[derive(Default)]
pub struct FakeJetStreamPublisherBackend {
    calls: Mutex<Vec<FakePublishCall>>,
    results: Mutex<VecDeque<Result<JetStreamPublishAck, JetStreamError>>>,
}

/// Fake delivery fixture for consumer tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeJetStreamDelivery {
    subject: String,
    headers: Option<async_nats::HeaderMap>,
    payload: Bytes,
}

/// Fake consumer backend for tests.
#[derive(Default)]
pub struct FakeJetStreamConsumerBackend {
    state: Arc<FakeConsumerState>,
}

type FakeJetStreamPublisherBackendPushSuccessAckSignature =
    fn(&FakeJetStreamPublisherBackend, &str, u64, bool) -> Result<(), JetStreamError>;
const _: FakeJetStreamPublisherBackendPushSuccessAckSignature =
    FakeJetStreamPublisherBackend::push_success_ack;

type FakeJetStreamPublisherBackendPushErrorSignature =
    fn(&FakeJetStreamPublisherBackend, JetStreamError) -> Result<(), JetStreamError>;
const _: FakeJetStreamPublisherBackendPushErrorSignature =
    FakeJetStreamPublisherBackend::push_error;

const _: fn(&FakeJetStreamPublisherBackend) -> Result<Vec<FakePublishCall>, JetStreamError> =
    FakeJetStreamPublisherBackend::calls;

impl FakeJetStreamDelivery {
    /// Constructs a fake delivery fixture.
    pub fn new(subject: &str, payload: impl Into<Bytes>) -> Self {
        Self::new_impl(subject, payload)
    }

    /// Constructs a fake delivery fixture with headers.
    pub fn with_headers(
        subject: &str,
        payload: impl Into<Bytes>,
        headers: async_nats::HeaderMap,
    ) -> Self {
        Self::with_headers_impl(subject, payload, headers)
    }
}

type FakeJetStreamConsumerBackendPushDeliverySignature =
    fn(&FakeJetStreamConsumerBackend, FakeJetStreamDelivery) -> Result<(), JetStreamError>;
const _: FakeJetStreamConsumerBackendPushDeliverySignature =
    FakeJetStreamConsumerBackend::push_delivery;

const _: fn(&FakeJetStreamConsumerBackend) -> Result<Vec<JetStreamAckDisposition>, JetStreamError> =
    FakeJetStreamConsumerBackend::dispositions;
