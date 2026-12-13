// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{JetStreamClientIdentity, JetStreamCredentials, JetStreamTlsPolicy};
use crate::error::JetStreamError;
use rcgen::{
    BasicConstraints, Certificate, CertificateParams, ExtendedKeyUsagePurpose, IsCa, Issuer,
    KeyPair, KeyUsagePurpose,
};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use secrecy::SecretBox;
use std::{sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use tokio_rustls::TlsAcceptor;

struct TestAuthority {
    certificate: Certificate,
    issuer: Issuer<'static, KeyPair>,
}

impl TestAuthority {
    fn new() -> Self {
        let mut params = CertificateParams::new(Vec::<String>::new()).expect("CA parameters");
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
        let key = KeyPair::generate().expect("CA key");
        let certificate = params.self_signed(&key).expect("CA certificate");
        Self {
            certificate,
            issuer: Issuer::new(params, key),
        }
    }

    fn leaf(
        &self,
        usage: ExtendedKeyUsagePurpose,
    ) -> (CertificateDer<'static>, PrivateKeyDer<'static>) {
        let mut params =
            CertificateParams::new(vec!["localhost".to_owned()]).expect("leaf parameters");
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        params.extended_key_usages = vec![usage];
        let key = KeyPair::generate().expect("leaf key");
        let certificate = params
            .signed_by(&key, &self.issuer)
            .expect("leaf certificate");
        (
            certificate.der().clone(),
            PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
        )
    }

    fn roots(&self) -> rustls::RootCertStore {
        let mut roots = rustls::RootCertStore::empty();
        roots.add(self.certificate.der().clone()).expect("CA root");
        roots
    }

    fn identity(&self) -> JetStreamClientIdentity {
        let (certificate, key) = self.leaf(ExtendedKeyUsagePurpose::ClientAuth);
        JetStreamClientIdentity::from_der(vec![certificate], SecretBox::new(Box::new(key)))
            .expect("matching identity")
    }
}

#[test]
fn identity_rejects_malformed_empty_oversized_and_mismatched_material() {
    let authority = TestAuthority::new();
    let (certificate, key) = authority.leaf(ExtendedKeyUsagePurpose::ClientAuth);
    let (_, wrong_key) = authority.leaf(ExtendedKeyUsagePurpose::ClientAuth);
    let malformed: PrivateKeyDer<'static> = PrivatePkcs8KeyDer::from(vec![1, 2, 3]).into();
    for (chain, key) in [
        (vec![certificate.clone()], wrong_key),
        (vec![certificate.clone()], malformed),
        (vec![], key.clone_key()),
        (vec![certificate.clone(); 9], key.clone_key()),
        (vec![CertificateDer::from(vec![0; 65_537])], key.clone_key()),
        (vec![CertificateDer::from(vec![])], key),
    ] {
        assert!(matches!(
            JetStreamClientIdentity::from_der(chain, SecretBox::new(Box::new(key))),
            Err(JetStreamError::InvalidConfiguration)
        ));
    }
}

#[tokio::test]
async fn mutual_tls_rejects_plaintext_before_connecting_and_redacts_identity() {
    let credentials = JetStreamCredentials::MutualTls(TestAuthority::new().identity());
    assert_eq!(
        format!("{credentials:?}"),
        "JetStreamCredentials { kind: \"mutual_tls\" }"
    );
    assert!(matches!(
        super::connect_with_credentials(
            "nats://127.0.0.1:1",
            JetStreamTlsPolicy::Disabled,
            &credentials,
        )
        .await,
        Err(JetStreamError::InvalidConfiguration)
    ));
}

// The mock speaks the real INFO -> TLS -> CONNECT/PING handshake. Rejection
// assertions therefore cover both certificate validation and credential ordering.
async fn exchange(
    server_authority: &TestAuthority,
    client_authority: &TestAuthority,
    credentials: JetStreamCredentials,
    server_roots: rustls::RootCertStore,
) -> (bool, bool) {
    #[allow(
        deprecated,
        reason = "Exercise mutual TLS against the same Ring backend as the adapter."
    )]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = rustls::server::WebPkiClientVerifier::builder_with_provider(
        Arc::new(client_authority.roots()),
        Arc::clone(&provider),
    )
    .build()
    .expect("client verifier");
    let (certificate, key) = server_authority.leaf(ExtendedKeyUsagePurpose::ServerAuth);
    let config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("TLS versions")
        .with_client_cert_verifier(verifier)
        .with_single_cert(vec![certificate], key)
        .expect("server identity");
    let acceptor = TlsAcceptor::from(Arc::new(config));
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
    let address = listener.local_addr().expect("address");
    let server = async move {
        let (mut stream, _) = listener.accept().await.map_err(|_| ())?;
        stream.write_all(b"INFO {\"server_id\":\"mtls\",\"server_name\":\"mtls\",\"version\":\"2.10.0\",\"proto\":1,\"tls_required\":true,\"tls_available\":true,\"auth_required\":true,\"max_payload\":1048576}\r\n").await.map_err(|_| ())?;
        let mut stream = acceptor.accept(stream).await.map_err(|_| ())?;
        assert_eq!(
            stream
                .get_ref()
                .1
                .peer_certificates()
                .expect("client certificate")
                .len(),
            1
        );
        let mut received = Vec::new();
        let mut buffer = [0_u8; 512];
        while received.len() <= 4_096 {
            let count = stream.read(&mut buffer).await.map_err(|_| ())?;
            if count == 0 {
                return Err(());
            }
            received.extend_from_slice(&buffer[..count]);
            if received.windows(6).any(|bytes| bytes == b"PING\r\n") {
                assert!(received.starts_with(b"CONNECT "));
                let end = received
                    .windows(2)
                    .position(|bytes| bytes == b"\r\n")
                    .expect("CONNECT line");
                let connect: serde_json::Value =
                    serde_json::from_slice(&received[8..end]).expect("CONNECT JSON");
                for field in ["jwt", "nkey", "sig"] {
                    assert!(connect[field].is_null(), "no signature credential");
                }
                stream.write_all(b"PONG\r\n").await.map_err(|_| ())?;
                return Ok(());
            }
        }
        Err(())
    };
    let url = format!("tls://localhost:{}", address.port());
    let client = super::connect_with_credentials_and_custom_tls_roots(
        &url,
        JetStreamTlsPolicy::Required,
        &credentials,
        server_roots,
    );
    let (server, client) = tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(server, client)
    })
    .await
    .expect("bounded TLS exchange");
    (server.is_ok(), client.is_ok())
}

#[tokio::test]
async fn matching_client_certificate_authenticates_without_signature_credentials() {
    let server = TestAuthority::new();
    let client = TestAuthority::new();
    assert_eq!(
        exchange(
            &server,
            &client,
            JetStreamCredentials::MutualTls(client.identity()),
            server.roots()
        )
        .await,
        (true, true)
    );
}

#[tokio::test]
async fn missing_client_certificate_is_rejected() {
    let server = TestAuthority::new();
    let client = TestAuthority::new();
    assert_eq!(
        exchange(&server, &client, JetStreamCredentials::None, server.roots()).await,
        (false, false)
    );
}

#[tokio::test]
async fn client_certificate_from_wrong_authority_is_rejected() {
    let server = TestAuthority::new();
    let client = TestAuthority::new();
    let unrelated = TestAuthority::new();
    assert_eq!(
        exchange(
            &server,
            &client,
            JetStreamCredentials::MutualTls(unrelated.identity()),
            server.roots()
        )
        .await,
        (false, false)
    );
}

#[tokio::test]
async fn untrusted_server_certificate_is_rejected() {
    let server = TestAuthority::new();
    let client = TestAuthority::new();
    let unrelated = TestAuthority::new();
    assert_eq!(
        exchange(
            &server,
            &client,
            JetStreamCredentials::MutualTls(client.identity()),
            unrelated.roots()
        )
        .await,
        (false, false)
    );
}
