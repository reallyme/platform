// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_grpc_server.proto. Do not edit.

/// Shared gRPC server runtime configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrpcServerConfig {
    bind_address: BindAddress,
    concurrency_limit: RuntimeConcurrencyLimit,
    connection_limits: ConnectionLimitConfig,
    stream_limits: StreamLimits,
}

/// Safe startup summary for gRPC server configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrpcServerConfigSummary {
    bind_address: BindAddress,
    concurrency_limit: RuntimeConcurrencyLimit,
    connection_limits: ConnectionLimitConfig,
    stream_limits: StreamLimits,
}

const _: fn(BindAddress) -> GrpcServerConfig = GrpcServerConfig::new;

const _: fn(BindAddress, RuntimeConcurrencyLimit) -> GrpcServerConfig =
    GrpcServerConfig::with_concurrency_limit;

const _: fn(GrpcServerConfig, StreamLimits) -> GrpcServerConfig =
    GrpcServerConfig::with_stream_limits;

const _: fn(GrpcServerConfig, ConnectionLimitConfig) -> GrpcServerConfig =
    GrpcServerConfig::with_connection_limits;

const _: fn(&GrpcServerConfig) -> BindAddress = GrpcServerConfig::bind_address;

const _: fn(&GrpcServerConfig) -> RuntimeConcurrencyLimit = GrpcServerConfig::concurrency_limit;

const _: fn(&GrpcServerConfig) -> StreamLimits = GrpcServerConfig::stream_limits;

const _: fn(&GrpcServerConfig) -> ConnectionLimitConfig = GrpcServerConfig::connection_limits;

const _: fn(&GrpcServerConfig) -> GrpcServerConfigSummary = GrpcServerConfig::startup_summary;

const _: fn(&GrpcServerConfigSummary) -> BindAddress = GrpcServerConfigSummary::bind_address;

const _: fn(&GrpcServerConfigSummary) -> RuntimeConcurrencyLimit =
    GrpcServerConfigSummary::concurrency_limit;

const _: fn(&GrpcServerConfigSummary) -> StreamLimits = GrpcServerConfigSummary::stream_limits;

const _: fn(&GrpcServerConfigSummary) -> ConnectionLimitConfig =
    GrpcServerConfigSummary::connection_limits;
