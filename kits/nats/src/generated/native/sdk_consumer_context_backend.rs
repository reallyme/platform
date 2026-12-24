// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/nats_sdk_consumer_context_backend.proto. Do not edit.

/// Internal JetStream context-backed consumer cache and reconnect handling.
#[derive(Debug)]
pub struct ContextConsumerBackend {
    context: async_nats::jetstream::Context,
    consumers: tokio::sync::RwLock<
        HashMap<ConsumerCacheKey, async_nats::jetstream::consumer::PullConsumer>,
    >,
    last_connection_state: tokio::sync::RwLock<async_nats::connection::State>,
}
