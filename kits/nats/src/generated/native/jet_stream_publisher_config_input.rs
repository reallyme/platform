// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.JetStreamPublisherConfigInput. Do not edit.

/// Validated native view of `JetStreamPublisherConfigInput`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JetStreamPublisherConfigInput<'a> {
    /// Enabled.
    pub enabled: bool,
    /// Nats url.
    pub nats_url: &'a str,
    /// Stream name.
    pub stream_name: &'a str,
    /// Subject.
    pub subject: &'a str,
    /// Publish timeout.
    pub publish_timeout: Duration,
    /// Max payload bytes.
    pub max_payload_bytes: usize,
    /// Tls policy.
    pub tls_policy: JetStreamTlsPolicy,
}
