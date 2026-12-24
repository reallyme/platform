// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/nats_sdk_message_id.proto. Do not edit.

/// Safe failure reasons for deterministic message-id generation.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum MessageIdErrorReason {
    /// The transcript exceeds SHA-256's supported input length.
    #[error("message-id transcript is too large")]
    InputTooLarge,
    /// The hashing backend could not complete the transcript.
    #[error("message-id hashing failed")]
    HashFailed,
}

const _: fn(&str, &[u8]) -> Result<String, MessageIdErrorReason> =
    self::deterministic_message_id_for_payload;

const _: fn(&str, &[&[u8]]) -> Result<String, MessageIdErrorReason> =
    self::deterministic_message_id_from_parts;

const _: fn(&str, &[&str]) -> Result<String, MessageIdErrorReason> = self::deterministic_message_id;
