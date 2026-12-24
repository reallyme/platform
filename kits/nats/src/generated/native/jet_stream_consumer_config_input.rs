// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.JetStreamConsumerConfigInput. Do not edit.

/// Validated native view of `JetStreamConsumerConfigInput`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JetStreamConsumerConfigInput<'a> {
    /// Enabled.
    pub enabled: bool,
    /// Nats url.
    pub nats_url: &'a str,
    /// Stream name.
    pub stream_name: &'a str,
    /// Consumer name.
    pub consumer_name: &'a str,
    /// Subject.
    pub subject: &'a str,
    /// Operation timeout.
    pub operation_timeout: Duration,
    /// Ack timeout.
    pub ack_timeout: Duration,
    /// Max ack pending.
    pub max_ack_pending: i64,
    /// Max deliver.
    pub max_deliver: i64,
    /// Deliver policy.
    pub deliver_policy: DeliverPolicy,
    /// Replay policy.
    pub replay_policy: ReplayPolicy,
    /// Inactive threshold.
    pub inactive_threshold: Duration,
    /// Num replicas.
    pub num_replicas: usize,
    /// Tls policy.
    pub tls_policy: JetStreamTlsPolicy,
}
