// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_grpc_reflection.proto. Do not edit.

/// gRPC reflection exposure mode.
///
/// Reflection is useful during local development, but it exposes service and
/// message metadata that can materially help an attacker enumerate an API
/// surface. Server-kit therefore rejects reflection in staging and production
/// even if a caller asks for it explicitly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GrpcReflectionMode {
    /// Reflection is disabled.
    #[default]
    Disabled,
    /// Reflection is only allowed in local/development environments.
    DevelopmentOnly,
}

const _: fn(ReflectionServiceBuilder, &'static [u8]) -> ReflectionServiceBuilder =
    ReflectionServiceBuilder::register_encoded_file_descriptor_set;

const _: fn(GrpcReflectionMode, ServiceEnvironment) -> Result<bool, GrpcReflectionError> =
    GrpcReflectionMode::enabled_for;

const _: fn(
    GrpcReflectionMode,
    ServiceEnvironment,
) -> Result<Option<ReflectionServiceBuilder>, GrpcReflectionError> = self::reflection_builder;
