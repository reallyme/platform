// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use rustls::client::ResolvesClientCert;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::sign::CertifiedKey;
use secrecy::{ExposeSecret, SecretBox};

use crate::error::JetStreamError;

const MAX_CERTIFICATE_CHAIN_LENGTH: usize = 8;
const MAX_DER_BYTES: usize = 64 * 1024;

/// Validated client certificate chain and provider-owned signing key.
///
/// The DER key is borrowed only while importing it into rustls' signing
/// provider. Its secret owner erases the input before construction returns.
pub struct JetStreamClientIdentity {
    certified_key: Arc<CertifiedKey>,
}

impl JetStreamClientIdentity {
    /// Imports a matching certificate and key without retaining a plaintext DER copy.
    pub fn from_der(
        certificate_chain: Vec<CertificateDer<'static>>,
        private_key: SecretBox<PrivateKeyDer<'static>>,
    ) -> Result<Self, JetStreamError> {
        if certificate_chain.is_empty()
            || certificate_chain.len() > MAX_CERTIFICATE_CHAIN_LENGTH
            || certificate_chain
                .iter()
                .any(|cert| cert.is_empty() || cert.len() > MAX_DER_BYTES)
            || private_key.expose_secret().secret_der().len() > MAX_DER_BYTES
        {
            return Err(JetStreamError::InvalidConfiguration);
        }
        let signing_key =
            rustls::crypto::ring::sign::any_supported_type(private_key.expose_secret())
                .map_err(|_| JetStreamError::InvalidConfiguration)?;
        let certified_key = CertifiedKey::new(certificate_chain, signing_key);
        certified_key
            .keys_match()
            .map_err(|_| JetStreamError::InvalidConfiguration)?;
        Ok(Self {
            certified_key: Arc::new(certified_key),
        })
    }

    pub(super) fn resolver(&self) -> Arc<dyn ResolvesClientCert> {
        Arc::new(ClientIdentityResolver(Arc::clone(&self.certified_key)))
    }
}

impl std::fmt::Debug for JetStreamClientIdentity {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("JetStreamClientIdentity")
            .finish_non_exhaustive()
    }
}

struct ClientIdentityResolver(Arc<CertifiedKey>);

impl std::fmt::Debug for ClientIdentityResolver {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ClientIdentityResolver")
            .finish_non_exhaustive()
    }
}

impl ResolvesClientCert for ClientIdentityResolver {
    fn resolve(
        &self,
        _root_hint_subjects: &[&[u8]],
        signature_schemes: &[rustls::SignatureScheme],
    ) -> Option<Arc<CertifiedKey>> {
        self.0
            .key
            .choose_scheme(signature_schemes)
            .map(|_| Arc::clone(&self.0))
    }

    fn has_certs(&self) -> bool {
        true
    }
}
