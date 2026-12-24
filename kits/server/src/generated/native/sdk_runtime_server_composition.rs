// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_server_composition.proto. Do not edit.

const _: fn(ServerRuntimeBuilder, ServerName) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::server_name;

const _: fn(ServerRuntimeBuilder, DeploymentRegion) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::deployment_region;

const _: fn(ServerRuntimeBuilder, ObservabilityConfig) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::observability_config;

const _: fn(ServerRuntimeBuilder, BuildInfo) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::build_info;

const _: fn(ServerRuntimeBuilder, Readiness) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::readiness;

const _: fn(ServerRuntimeBuilder, ShutdownTimeout) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::shutdown_timeout;

const _: fn(ServerRuntimeBuilder, ReadinessDrainDelay) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::readiness_drain_delay;

const _: fn(ServerRuntimeBuilder, ShutdownTimeout) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::cleanup_timeout;

const _: fn(ServerRuntimeBuilder, ShutdownTimeout) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::fast_shutdown_timeout;

const _: fn(ServerRuntimeBuilder, ShutdownPolicy) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::shutdown_policy;

const _: fn(ServerRuntimeBuilder, StartupBanner) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::startup_banner;

const _: fn(ServerRuntimeBuilder, HttpServerSpec) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::http_server;

const _: fn(ServerRuntimeBuilder, RuntimeApp) -> ServerRuntimeBuilder = ServerRuntimeBuilder::app;

const _: fn(ServerRuntimeBuilder, RuntimeStartupCheck) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::startup_check;

const _: fn(ServerRuntimeBuilder, RuntimeBackgroundTask) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::background_task;

const _: fn(ServerRuntimeBuilder, RuntimeCriticalTask) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::critical_task;

const _: fn(ServerRuntimeBuilder, ServerRuntimePhaseReporter) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::phase_reporter;

const _: fn(ServerRuntimeBuilder) -> Result<ServerRuntime, ServerRuntimeError> =
    ServerRuntimeBuilder::build;

#[cfg(feature = "tonic-grpc")]
const _: fn(ServerRuntimeBuilder, GrpcServerSpec) -> ServerRuntimeBuilder =
    ServerRuntimeBuilder::grpc_server;
