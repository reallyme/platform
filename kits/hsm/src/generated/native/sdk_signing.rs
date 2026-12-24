// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/hsm_sdk_signing.proto. Do not edit.

/// Public identity pinned from a workload's trusted configuration.
#[derive(Clone, Eq, PartialEq)]
pub struct Key {
    algorithm: Algorithm,
    spki: Arc<[u8]>,
    fingerprint: [u8; 32],
}

/// Canonically encoded signature. Providers verify it before returning it.
#[derive(ZeroizeOnDrop)]
pub struct Signature(Zeroizing<Box<[u8]>>);

/// A signing error without input bytes, key configuration, or provider diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("HSM operation failed: {reason}")]
pub struct Error {
    reason: ErrorReason,
}

/// Supported key algorithm and signature semantics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Algorithm {
    /// ECDSA P-256 over a SHA-256 digest. The signature is fixed-width R || S.
    Es256,
    /// Pure ML-DSA-44 with an empty context.
    MlDsa44,
    /// Pure ML-DSA-65 with an empty context.
    MlDsa65,
    /// Pure ML-DSA-87 with an empty context.
    MlDsa87,
}

/// The exact input to the requested signing operation.
#[derive(Clone, Copy)]
pub enum Input<'a> {
    /// Original message, passed only to pure ML-DSA.
    Message(&'a [u8]),
    /// The exact SHA-256 digest, passed only to ES256.
    Sha256Digest(&'a [u8; 32]),
}

/// Failure classes surfaced across provider and workload boundaries.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum ErrorReason {
    /// The trusted public key is invalid or unsupported.
    #[error("invalid signing key")]
    InvalidKey,
    /// The message size or input mode is invalid.
    #[error("invalid signing input")]
    InvalidInput,
    /// The workload or provider credential lacks permission to sign.
    #[error("signing denied")]
    Denied,
    /// No signing operation was accepted by the provider.
    #[error("signing provider unavailable")]
    Unavailable,
    /// The provider may have signed. The caller must reconcile before retrying.
    #[error("signing outcome unknown")]
    OutcomeUnknown,
    /// The returned signature failed validation.
    #[error("invalid signature")]
    InvalidSignature,
}

/// In-flight signing operation borrowing the original input.
pub type Signing<'a> = Pin<Box<dyn Future<Output = Result<Signature, Error>> + Send + 'a>>;

/// A capability to sign with exactly one configured key.
pub trait Signer: Send + Sync {
    /// Public identity of the key bound to the capability.
    fn key(&self) -> &Key;
    /// Sign and verify the result against the bound key.
    fn sign<'a>(&'a self, input: Input<'a>) -> Signing<'a>;
}

const _: fn(Algorithm) -> usize = Algorithm::signature_bytes;

const _: fn(Algorithm, &[u8]) -> Result<Key, Error> = Key::new;

impl Key {
    /// Algorithm bound to this key.
    pub const fn algorithm(&self) -> Algorithm {
        self.algorithm
    }

    /// DER SubjectPublicKeyInfo from deployment configuration.
    pub fn spki_der(&self) -> &[u8] {
        &self.spki
    }

    /// SHA-256 of the pinned DER.
    pub const fn fingerprint(&self) -> &[u8; 32] {
        &self.fingerprint
    }
}

impl Input<'_> {
    /// Reject incompatible modes before contacting a provider.
    pub fn validate(self, algorithm: Algorithm) -> Result<(), Error> {
        self.validate_impl(algorithm)
    }
}

const _: fn(Algorithm, &[u8]) -> Result<Signature, Error> = Signature::from_bytes;

impl Signature {
    /// Canonical signature bytes for the consuming protocol.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl Error {
    /// Classify an operation failure.
    pub const fn reason(self) -> ErrorReason {
        self.reason
    }
}

/// Interoperable upper bound for pure message signing.
pub const MAX_MESSAGE_BYTES: usize = 500000;
