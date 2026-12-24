// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/valkey_sdk_config.proto. Do not edit.

/// Validated Valkey client configuration.
pub struct ValkeyConfig {
    host: String,
    port: u16,
    database: u32,
    username: Option<SecretString>,
    password: Option<SecretString>,
    key_prefix: String,
    transport_security: ValkeyTransportSecurity,
    tls_trust: ValkeyTlsTrust,
    connection_timeout: Duration,
    response_timeout: Duration,
    retry_attempts: u32,
    concurrency_limit: u32,
    pipeline_buffer_size: u32,
}

/// Valkey transport security policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValkeyTransportSecurity {
    /// Require certificate-validated TLS.
    RequireTls,
    /// Permit plaintext only in explicitly selected development composition.
    AllowPlaintextForDevelopment,
}

/// Certificate roots trusted by Valkey TLS connections.
#[derive(Clone, PartialEq, Eq)]
pub enum ValkeyTlsTrust {
    /// Use the maintained public roots compiled into the Valkey client.
    WebPkiRoots,
    /// Trust only certificates chaining to this private CA PEM file.
    CustomRootCertificate(PathBuf),
}

const _: fn(ValkeyConfigInput) -> ValkeyResult<ValkeyConfig> = ValkeyConfig::new;

const _: fn(&str) -> ValkeyResult<ValkeyConfig> = ValkeyConfig::from_env_prefix;

const _: fn(&ValkeyConfig) -> &str = ValkeyConfig::host;

const _: fn(&ValkeyConfig) -> Option<&SecretString> = ValkeyConfig::username;

const _: fn(&ValkeyConfig) -> Option<&SecretString> = ValkeyConfig::password;

const _: fn(&ValkeyConfig) -> &str = ValkeyConfig::key_prefix;

impl ValkeyConfig {
    /// Returns the server TCP port.
    pub const fn port(&self) -> u16 {
        self.port
    }

    /// Returns the logical database number.
    pub const fn database(&self) -> u32 {
        self.database
    }

    /// Returns the transport security policy.
    pub const fn transport_security(&self) -> ValkeyTransportSecurity {
        self.transport_security
    }

    /// Returns the certificate trust policy used for TLS connections.
    pub const fn tls_trust(&self) -> &ValkeyTlsTrust {
        &self.tls_trust
    }

    /// Returns the connection establishment deadline.
    pub const fn connection_timeout(&self) -> Duration {
        self.connection_timeout
    }

    /// Returns the command response deadline.
    pub const fn response_timeout(&self) -> Duration {
        self.response_timeout
    }

    /// Returns automatic reconnect attempts.
    pub const fn retry_attempts(&self) -> u32 {
        self.retry_attempts
    }

    /// Returns the in-flight command ceiling.
    pub const fn concurrency_limit(&self) -> u32 {
        self.concurrency_limit
    }

    /// Returns the outbound pipeline queue bound.
    pub const fn pipeline_buffer_size(&self) -> u32 {
        self.pipeline_buffer_size
    }
}
