// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use reallyme_hsm_kit::{Algorithm, ErrorReason, Input, Key, MAX_MESSAGE_BYTES, Signature};

#[test]
#[allow(clippy::expect_used, reason = "deterministic test data")]
fn validates_algorithm_input_and_message_limit() {
    let digest = [0; 32];
    assert!(
        Input::Sha256Digest(&digest)
            .validate(Algorithm::Es256)
            .is_ok()
    );
    assert!(Input::Message(&[]).validate(Algorithm::MlDsa44).is_ok());
    assert_eq!(
        Input::Sha256Digest(&digest)
            .validate(Algorithm::MlDsa65)
            .err()
            .map(|e| e.reason()),
        Some(ErrorReason::InvalidInput),
    );
    assert_eq!(
        Input::Message(&digest)
            .validate(Algorithm::Es256)
            .err()
            .map(|e| e.reason()),
        Some(ErrorReason::InvalidInput),
    );
    let oversized = vec![0; MAX_MESSAGE_BYTES.checked_add(1).expect("test length")];
    assert!(
        Input::Message(&oversized)
            .validate(Algorithm::MlDsa87)
            .is_err()
    );
}

#[test]
#[allow(clippy::expect_used, reason = "deterministic test data")]
fn pins_key_bytes_and_checks_signature_lengths() {
    let der = [0x30, 0x00];
    let key = Key::new(Algorithm::Es256, &der).expect("bounded identity");
    let other = Key::new(Algorithm::Es256, &[0x30, 0x01]).expect("bounded identity");
    assert_eq!(key.spki_der(), der);
    // Public pins must remain byte-compatible across digest provider upgrades.
    assert_eq!(
        key.fingerprint(),
        &[
            0xe4, 0xf6, 0x0d, 0x0a, 0xa6, 0xd7, 0xf3, 0xd3, 0xb6, 0xa6, 0x49, 0x4b, 0x1c, 0x86,
            0x1b, 0x99, 0xf6, 0x49, 0xc6, 0xf9, 0xec, 0x51, 0xab, 0xaf, 0x20, 0x1b, 0x20, 0xf2,
            0x97, 0x32, 0x7c, 0x95
        ]
    );
    assert_ne!(key.fingerprint(), other.fingerprint());
    assert!(Key::new(Algorithm::Es256, &[]).is_err());
    for algorithm in [
        Algorithm::Es256,
        Algorithm::MlDsa44,
        Algorithm::MlDsa65,
        Algorithm::MlDsa87,
    ] {
        let bytes = vec![1; algorithm.signature_bytes()];
        assert!(Signature::from_bytes(algorithm, &bytes).is_ok());
        assert!(Signature::from_bytes(algorithm, &[]).is_err());
    }
}
