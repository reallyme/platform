// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/nats_sdk_config_client_identity.proto. Do not edit.

/// Validated client certificate chain and provider-owned signing key.
///
/// The DER key is borrowed only while importing it into rustls' signing
/// provider. Its secret owner erases the input before construction returns.
pub struct JetStreamClientIdentity {
    certified_key: Arc<CertifiedKey>,
}

type JetStreamClientIdentityFromDerSignature =
    fn(
        Vec<CertificateDer<'static>>,
        SecretBox<PrivateKeyDer<'static>>,
    ) -> Result<JetStreamClientIdentity, JetStreamError>;
const _: JetStreamClientIdentityFromDerSignature = JetStreamClientIdentity::from_der;
