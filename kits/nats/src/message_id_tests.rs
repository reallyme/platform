// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{
    deterministic_message_id, deterministic_message_id_for_payload,
    deterministic_message_id_from_parts,
};

#[test]
fn deterministic_payload_helper_is_stable() {
    let first = deterministic_message_id_for_payload("reallyme.spider.requests.v1", b"abc")
        .expect("bounded transcript");
    let second = deterministic_message_id_for_payload("reallyme.spider.requests.v1", b"abc")
        .expect("bounded transcript");

    assert_eq!(first, second);
    assert_eq!(
        first,
        "fc75b12c989bcaccf3ae39d419b6345d45a09558abfdab0aaefc66e284f550c4"
    );
}

#[test]
fn message_id_preserves_the_length_prefixed_transcript() {
    assert_eq!(
        deterministic_message_id_from_parts("reallyme.profile.updated.v1", &[b"a", b"bc"])
            .expect("bounded transcript"),
        "ae1c5f0e8208017d8bb42801e7f67e55070ada0926ad87550bc430d50476efb7"
    );
    assert_eq!(
        deterministic_message_id_from_parts("", &[]).expect("empty transcript"),
        "af5570f5a1810b7af78caf4bc70a660f0df51e42baf91d4de5b2328de0e83dfc"
    );
}

#[test]
fn different_subjects_produce_different_ids() {
    let first = deterministic_message_id_for_payload("reallyme.spider.requests.v1", b"abc")
        .expect("bounded transcript");
    let second = deterministic_message_id_for_payload("reallyme.spider.results.v1", b"abc")
        .expect("bounded transcript");

    assert_ne!(first, second);
}

#[test]
fn different_parts_produce_different_ids() {
    let first = deterministic_message_id_from_parts("reallyme.profile.updated.v1", &[b"a", b"bc"])
        .expect("bounded transcript");
    let second = deterministic_message_id_from_parts("reallyme.profile.updated.v1", &[b"ab", b"c"])
        .expect("bounded transcript");

    assert_ne!(first, second);
}

#[test]
fn string_parts_helper_is_deterministic() {
    let first = deterministic_message_id("reallyme.handle.assigned.v1", &["alice", "42"])
        .expect("bounded transcript");
    let second = deterministic_message_id("reallyme.handle.assigned.v1", &["alice", "42"])
        .expect("bounded transcript");

    assert_eq!(first, second);
}

#[test]
fn hash_failures_have_finite_safe_reasons() {
    use reallyme_crypto::core::CryptoError;

    assert_eq!(
        super::classify_hash_error(CryptoError::PRIMITIVE_INVALID_LENGTH),
        super::MessageIdErrorReason::InputTooLarge
    );
    assert_eq!(
        super::classify_hash_error(CryptoError::BACKEND_INVALID_STATE),
        super::MessageIdErrorReason::HashFailed
    );
}
