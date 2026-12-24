// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{future::Future, pin::Pin, sync::Arc};

use reallyme_crypto::sha2;
use zeroize::{ZeroizeOnDrop, Zeroizing};

include!("generated/native/sdk_signing.rs");

const MAX_SPKI_BYTES: usize = 4096;

impl Algorithm {
    /// Length in bytes of the canonical signature encoding.
    pub const fn signature_bytes(self) -> usize {
        match self {
            Self::Es256 => 64,
            Self::MlDsa44 => 2420,
            Self::MlDsa65 => 3309,
            Self::MlDsa87 => 4627,
        }
    }
}

impl Key {
    /// Bind an algorithm to a trusted DER SubjectPublicKeyInfo.
    ///
    /// A signer must parse this public key, check the algorithm and verify the
    /// returned signature against it before yielding a result.
    pub fn new(algorithm: Algorithm, spki: &[u8]) -> Result<Self, Error> {
        if spki.is_empty() || spki.len() > MAX_SPKI_BYTES {
            return Err(ErrorReason::InvalidKey.into());
        }
        Ok(Self {
            algorithm,
            spki: spki.into(),
            fingerprint: *sha2::digest(spki).as_bytes(),
        })
    }
}

impl Input<'_> {
    fn validate_impl(self, algorithm: Algorithm) -> Result<(), Error> {
        match (algorithm, self) {
            (Algorithm::Es256, Self::Sha256Digest(_)) => Ok(()),
            (
                Algorithm::MlDsa44 | Algorithm::MlDsa65 | Algorithm::MlDsa87,
                Self::Message(message),
            ) if message.len() <= MAX_MESSAGE_BYTES => Ok(()),
            (_, _) => Err(ErrorReason::InvalidInput.into()),
        }
    }
}

impl Signature {
    /// Check the encoding length for the requested algorithm.
    pub fn from_bytes(algorithm: Algorithm, bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() != algorithm.signature_bytes() {
            return Err(ErrorReason::InvalidSignature.into());
        }
        Ok(Self(Zeroizing::new(bytes.into())))
    }
}

impl From<ErrorReason> for Error {
    fn from(reason: ErrorReason) -> Self {
        Self { reason }
    }
}
