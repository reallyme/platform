// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Deterministic message-id helpers for JetStream dedupe.

use reallyme_codec::hex::bytes_to_lower_hex;
use reallyme_crypto::core::CryptoError;
use reallyme_crypto::sha2::Sha2_256Hasher;
use thiserror::Error;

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

/// Returns a deterministic message id derived from a subject and full payload.
/// Returns a typed error when the transcript cannot be hashed within SHA-256's limit.
pub fn deterministic_message_id_for_payload(
    subject: &str,
    payload: &[u8],
) -> Result<String, MessageIdErrorReason> {
    deterministic_message_id_from_parts(subject, &[payload])
}

/// Returns a deterministic message id derived from a subject and ordered parts.
/// Returns a typed error when the transcript cannot be hashed within SHA-256's limit.
pub fn deterministic_message_id_from_parts(
    subject: &str,
    parts: &[&[u8]],
) -> Result<String, MessageIdErrorReason> {
    hash_parts(subject, parts.iter().copied())
}

/// Returns a deterministic message id derived from arbitrary ordered text parts.
/// Returns a typed error when the transcript cannot be hashed within SHA-256's limit.
pub fn deterministic_message_id(
    subject: &str,
    parts: &[&str],
) -> Result<String, MessageIdErrorReason> {
    hash_parts(subject, parts.iter().map(|part| part.as_bytes()))
}

fn hash_parts<T: AsRef<[u8]>>(
    subject: &str,
    parts: impl IntoIterator<Item = T>,
) -> Result<String, MessageIdErrorReason> {
    // The hasher zeroizes buffered input; no concatenated payload copies or
    // reallocations may leave earlier transcript fragments in freed memory.
    let mut hasher = Sha2_256Hasher::new();
    append_length_prefixed_bytes(&mut hasher, subject.as_bytes())?;
    for part in parts {
        append_length_prefixed_bytes(&mut hasher, part.as_ref())?;
    }
    let digest = hasher.finalize().map_err(classify_hash_error)?;
    Ok(bytes_to_lower_hex(digest.as_bytes()))
}

fn append_length_prefixed_bytes(
    hasher: &mut Sha2_256Hasher,
    value: &[u8],
) -> Result<(), MessageIdErrorReason> {
    let length = u64::try_from(value.len()).map_err(|_| MessageIdErrorReason::InputTooLarge)?;
    hasher
        .update(&length.to_be_bytes())
        .map_err(classify_hash_error)?;
    hasher.update(value).map_err(classify_hash_error)
}

fn classify_hash_error(error: CryptoError) -> MessageIdErrorReason {
    if error == CryptoError::PRIMITIVE_INVALID_LENGTH {
        MessageIdErrorReason::InputTooLarge
    } else {
        MessageIdErrorReason::HashFailed
    }
}

#[cfg(test)]
#[path = "message_id_tests.rs"]
mod tests;
