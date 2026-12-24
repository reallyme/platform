// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::StreamLimits;
use super::concurrency::DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT;
use super::concurrency::{ConnectionLimitConfig, RuntimeConcurrencyLimit};
use super::network::BindAddress;

include!("../generated/native/sdk_config_grpc_server.rs");

impl GrpcServerConfig {
    /// Constructs validated gRPC server configuration.
    pub fn new(bind_address: BindAddress) -> Self {
        Self {
            bind_address,
            concurrency_limit: DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT,
            stream_limits: StreamLimits::for_listener(DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT),
            connection_limits: ConnectionLimitConfig::secure_defaults(),
        }
    }

    /// Constructs gRPC server configuration with an explicit in-flight request limit.
    pub fn with_concurrency_limit(
        bind_address: BindAddress,
        concurrency_limit: RuntimeConcurrencyLimit,
    ) -> Self {
        Self {
            bind_address,
            concurrency_limit,
            stream_limits: StreamLimits::for_listener(concurrency_limit),
            connection_limits: ConnectionLimitConfig::secure_defaults(),
        }
    }

    /// Overrides response stream budgets independently of unary requests.
    pub fn with_stream_limits(mut self, limits: StreamLimits) -> Self {
        self.stream_limits = limits;
        self
    }

    /// Returns a copy with validated listener connection admission bounds.
    pub fn with_connection_limits(mut self, limits: ConnectionLimitConfig) -> Self {
        self.connection_limits = limits;
        self
    }

    /// Returns the validated bind address.
    pub fn bind_address(&self) -> BindAddress {
        self.bind_address
    }

    /// Returns the validated in-flight request limit.
    pub fn concurrency_limit(&self) -> RuntimeConcurrencyLimit {
        self.concurrency_limit
    }

    /// Returns response stream capacity and deadlines.
    pub fn stream_limits(&self) -> StreamLimits {
        self.stream_limits
    }

    /// Returns validated listener connection admission bounds.
    pub fn connection_limits(&self) -> ConnectionLimitConfig {
        self.connection_limits
    }

    /// Returns a startup-safe configuration summary.
    pub fn startup_summary(&self) -> GrpcServerConfigSummary {
        GrpcServerConfigSummary {
            bind_address: self.bind_address,
            concurrency_limit: self.concurrency_limit,
            connection_limits: self.connection_limits,
            stream_limits: self.stream_limits,
        }
    }
}

impl GrpcServerConfigSummary {
    /// Returns the validated bind address.
    pub fn bind_address(&self) -> BindAddress {
        self.bind_address
    }

    /// Returns the validated in-flight request limit.
    pub fn concurrency_limit(&self) -> RuntimeConcurrencyLimit {
        self.concurrency_limit
    }

    /// Returns stream capacity and deadlines.
    pub fn stream_limits(&self) -> StreamLimits {
        self.stream_limits
    }

    /// Returns listener connection admission bounds.
    pub fn connection_limits(&self) -> ConnectionLimitConfig {
        self.connection_limits
    }
}
