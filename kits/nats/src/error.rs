// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;

include!("generated/native/sdk_error.rs");

impl JetStreamError {
    /// Returns the stable low-cardinality failure reason.
    pub const fn reason(self) -> JetStreamErrorReason {
        match self {
            Self::InvalidConfiguration => JetStreamErrorReason::InvalidConfiguration,
            Self::Disabled => JetStreamErrorReason::Disabled,
            Self::ConnectFailed => JetStreamErrorReason::ConnectFailed,
            Self::StreamLookupFailed => JetStreamErrorReason::StreamLookupFailed,
            Self::ConsumerInitializationFailed => {
                JetStreamErrorReason::ConsumerInitializationFailed
            }
            Self::ConsumerConfigurationMismatch => {
                JetStreamErrorReason::ConsumerConfigurationMismatch
            }
            Self::PayloadTooLarge => JetStreamErrorReason::PayloadTooLarge,
            Self::InvalidMessageId => JetStreamErrorReason::InvalidMessageId,
            Self::MessageIdGenerationFailed => JetStreamErrorReason::MessageIdGenerationFailed,
            Self::SyncPrimitivePoisoned => JetStreamErrorReason::SyncPrimitivePoisoned,
            Self::PublishNotAcknowledged => JetStreamErrorReason::PublishNotAcknowledged,
            Self::PullFailed => JetStreamErrorReason::PullFailed,
            Self::AcknowledgmentFailed => JetStreamErrorReason::AcknowledgmentFailed,
        }
    }
}
