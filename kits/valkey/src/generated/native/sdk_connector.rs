// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/valkey_sdk_connector.proto. Do not edit.

/// Low-cardinality readiness snapshot for a Valkey connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValkeyHealthReport {
    /// Whether certificate-validated TLS is active.
    pub tls_enabled: bool,
    /// Selected logical database number.
    pub database: u32,
    /// Protocol negotiated by the connector.
    pub protocol: ValkeyProtocolVersion,
}

/// Reconnecting, multiplexed Valkey database connector.
///
/// The connector is cheap to clone and shares one bounded connection manager.
/// Its generic query methods discard driver diagnostics and expose only stable
/// kit errors, while typed convenience methods provide common cache, lease,
/// and counter behavior.
#[derive(Clone)]
pub struct ValkeyConnector {
    connection: ConnectionManager,
    key_prefix: Vec<u8>,
    database: u32,
    tls_enabled: bool,
}

/// Wire protocol selected for managed Valkey connections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValkeyProtocolVersion {
    /// RESP3, required by this connector for modern typed responses and push
    /// handling during reconnect detection.
    Resp3,
}

type ValkeyConnectorNamespacedKeySignature =
    fn(&ValkeyConnector, &ValkeyKey) -> ValkeyResult<Zeroizing<Vec<u8>>>;
const _: ValkeyConnectorNamespacedKeySignature = ValkeyConnector::namespaced_key;

impl ValkeyConnector {
    /// Establishes and authenticates the initial connection.
    pub async fn connect(config: &ValkeyConfig) -> ValkeyResult<Self> {
        Self::connect_impl(config).await
    }

    /// Verifies that the server accepts commands on the current connection.
    pub async fn health_check(&self) -> ValkeyResult<()> {
        self.health_check_impl().await
    }

    /// Verifies readiness and returns bounded, non-sensitive connector state.
    pub async fn health_report(&self) -> ValkeyResult<ValkeyHealthReport> {
        self.health_report_impl().await
    }

    /// Executes an app-owned command through the bounded managed connection.
    ///
    /// Command names must be fixed by application code. Untrusted data belongs
    /// only in encoded command arguments, never in the command name. Apps that
    /// use keys should call [`Self::namespaced_key`] so deployments retain
    /// namespace isolation. Raw driver diagnostics are discarded at this
    /// boundary and never become application errors or logs.
    pub async fn query<T>(&self, command: &ValkeyCommand) -> ValkeyResult<T>
    where
        T: FromRedisValue,
    {
        self.query_impl::<T>(command).await
    }

    /// Executes an app-owned pipeline through the bounded managed connection.
    ///
    /// A pipeline is not atomic unless the caller explicitly enables
    /// transaction mode on the pipeline. The same namespace and untrusted-input
    /// requirements as [`Self::query`] apply.
    pub async fn query_pipeline<T>(&self, pipeline: &ValkeyPipeline) -> ValkeyResult<T>
    where
        T: FromRedisValue,
    {
        self.query_pipeline_impl::<T>(pipeline).await
    }

    /// Reads a value, returning `None` when the key is absent or expired.
    pub async fn get(&self, key: &ValkeyKey) -> ValkeyResult<Option<ValkeyValue>> {
        self.get_impl(key).await
    }

    /// Stores a value with a mandatory expiration.
    pub async fn set_with_ttl(
        &self,
        key: &ValkeyKey,
        value: &ValkeyValue,
        ttl: ValkeyTimeToLive,
    ) -> ValkeyResult<()> {
        self.set_with_ttl_impl(key, value, ttl).await
    }

    /// Acquires a lease only when its key is absent, always with an expiration.
    pub async fn set_if_absent_with_ttl(
        &self,
        key: &ValkeyKey,
        value: &ValkeyValue,
        ttl: ValkeyTimeToLive,
    ) -> ValkeyResult<bool> {
        self.set_if_absent_with_ttl_impl(key, value, ttl).await
    }

    /// Deletes a key and reports whether it existed.
    pub async fn delete(&self, key: &ValkeyKey) -> ValkeyResult<bool> {
        self.delete_impl(key).await
    }

    /// Atomically releases a lease only when the stored token still matches.
    pub async fn release_lease(
        &self,
        key: &ValkeyKey,
        lease_token: &ValkeyValue,
    ) -> ValkeyResult<bool> {
        self.release_lease_impl(key, lease_token).await
    }

    /// Atomically increments a counter and sets its TTL only when first created.
    pub async fn increment_with_ttl(
        &self,
        key: &ValkeyKey,
        increment: NonZeroU64,
        ttl: ValkeyTimeToLive,
    ) -> ValkeyResult<u64> {
        self.increment_with_ttl_impl(key, increment, ttl).await
    }
}
