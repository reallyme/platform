// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_adapters_connect_conventions.proto. Do not edit.

/// Conventions for app-owned Connect RPC adapters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ConnectAdapterConventions;

const _: fn(ConnectAdapterConventions) -> ConnectSchemaSource =
    ConnectAdapterConventions::schema_source;

const _: fn(ConnectAdapterConventions) -> ConnectServiceTerminologyPolicy =
    ConnectAdapterConventions::service_terminology;

const _: fn(ConnectAdapterConventions) -> ConnectCodeGenerationWorkflow =
    ConnectAdapterConventions::code_generation_workflow;

const _: fn(ConnectAdapterConventions) -> ConnectRuntimeIntegrationPolicy =
    ConnectAdapterConventions::runtime_integration;

const _: fn(ConnectAdapterConventions) -> ConnectFrameworkPolicy =
    ConnectAdapterConventions::framework_policy;

const _: fn(ConnectAdapterConventions) -> ConnectProtocolEncoding =
    ConnectAdapterConventions::default_encoding;

const _: fn(ConnectAdapterConventions) -> ConnectPublicEncodingPolicy =
    ConnectAdapterConventions::public_encoding_policy;

const _: fn(ConnectAdapterConventions) -> ConnectJsonCompatibilityPolicy =
    ConnectAdapterConventions::json_compatibility_policy;

const _: fn(ConnectAdapterConventions) -> ConnectErrorMappingPolicy =
    ConnectAdapterConventions::error_mapping;

const _: fn(ConnectAdapterConventions) -> ConnectRequestEnvelopePolicy =
    ConnectAdapterConventions::request_envelope;

const _: fn(ConnectAdapterConventions) -> ConnectDeadlineMetadataPolicy =
    ConnectAdapterConventions::deadline_metadata;

const _: fn(ConnectAdapterConventions) -> ConnectAuthMetadataPolicy =
    ConnectAdapterConventions::auth_metadata;

const _: fn(ConnectAdapterConventions) -> ConnectIdempotencyMetadataPolicy =
    ConnectAdapterConventions::idempotency_metadata;

const _: fn(ConnectAdapterConventions) -> ConnectVersioningPolicy =
    ConnectAdapterConventions::versioning;

const _: fn(ConnectAdapterConventions) -> ConnectWebCompatibilityPolicy =
    ConnectAdapterConventions::connect_web_compatibility;

const _: fn(ConnectAdapterConventions) -> bool = ConnectAdapterConventions::app_starts_listener;

const _: fn(ConnectAdapterConventions) -> bool = ConnectAdapterConventions::http_json_is_canonical;
