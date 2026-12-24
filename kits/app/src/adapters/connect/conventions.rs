// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

include!("../../generated/native/connect_schema_source.rs");

include!("../../generated/native/connect_service_terminology_policy.rs");

include!("../../generated/native/connect_code_generation_workflow.rs");

include!("../../generated/native/connect_runtime_integration_policy.rs");

include!("../../generated/native/connect_framework_policy.rs");

include!("../../generated/native/connect_protocol_encoding.rs");

include!("../../generated/native/connect_public_encoding_policy.rs");

include!("../../generated/native/connect_json_compatibility_policy.rs");

include!("../../generated/native/connect_error_mapping_policy.rs");

include!("../../generated/native/connect_request_envelope_policy.rs");

include!("../../generated/native/connect_deadline_metadata_policy.rs");

include!("../../generated/native/connect_auth_metadata_policy.rs");

include!("../../generated/native/connect_idempotency_metadata_policy.rs");

include!("../../generated/native/connect_versioning_policy.rs");

include!("../../generated/native/connect_web_compatibility_policy.rs");

include!("../../generated/native/sdk_adapters_connect_conventions.rs");

impl ConnectAdapterConventions {
    /// Returns the canonical schema source.
    pub const fn schema_source(self) -> ConnectSchemaSource {
        ConnectSchemaSource::BufProtobuf
    }

    /// Returns the terminology boundary for protobuf `service` declarations.
    pub const fn service_terminology(self) -> ConnectServiceTerminologyPolicy {
        ConnectServiceTerminologyPolicy::ProtoServiceIsAppOwnedRpcSurface
    }

    /// Returns the required Rust code-generation workflow.
    pub const fn code_generation_workflow(self) -> ConnectCodeGenerationWorkflow {
        ConnectCodeGenerationWorkflow::BufGenerateBeforeRustChecks
    }

    /// Returns the runtime integration policy.
    pub const fn runtime_integration(self) -> ConnectRuntimeIntegrationPolicy {
        ConnectRuntimeIntegrationPolicy::TowerNativeRouter
    }

    /// Returns the framework coupling policy.
    pub const fn framework_policy(self) -> ConnectFrameworkPolicy {
        ConnectFrameworkPolicy::FrameworkAgnosticHandlers
    }

    /// Returns the default wire encoding.
    pub const fn default_encoding(self) -> ConnectProtocolEncoding {
        ConnectProtocolEncoding::ProtobufBinary
    }

    /// Returns the public RPC encoding posture.
    pub const fn public_encoding_policy(self) -> ConnectPublicEncodingPolicy {
        ConnectPublicEncodingPolicy::BinaryProtobufFirst
    }

    /// Returns the JSON compatibility posture.
    pub const fn json_compatibility_policy(self) -> ConnectJsonCompatibilityPolicy {
        ConnectJsonCompatibilityPolicy::CompatibilityOnlyByException
    }

    /// Returns the public error mapping policy.
    pub const fn error_mapping(self) -> ConnectErrorMappingPolicy {
        ConnectErrorMappingPolicy::TypedPublicContractOnly
    }

    /// Returns the request/response envelope policy.
    pub const fn request_envelope(self) -> ConnectRequestEnvelopePolicy {
        ConnectRequestEnvelopePolicy::ProtoMessagesAreCanonical
    }

    /// Returns the deadline/timeout metadata policy.
    pub const fn deadline_metadata(self) -> ConnectDeadlineMetadataPolicy {
        ConnectDeadlineMetadataPolicy::RespectCallerDeadlineWithinHostMaximum
    }

    /// Returns the authentication metadata policy.
    pub const fn auth_metadata(self) -> ConnectAuthMetadataPolicy {
        ConnectAuthMetadataPolicy::ExtractAndRedact
    }

    /// Returns the idempotency metadata policy.
    pub const fn idempotency_metadata(self) -> ConnectIdempotencyMetadataPolicy {
        ConnectIdempotencyMetadataPolicy::ReviewedPerMethod
    }

    /// Returns the versioning policy.
    pub const fn versioning(self) -> ConnectVersioningPolicy {
        ConnectVersioningPolicy::VersionedProtoPackages
    }

    /// Returns the Connect-Web compatibility policy.
    pub const fn connect_web_compatibility(self) -> ConnectWebCompatibilityPolicy {
        ConnectWebCompatibilityPolicy::SameProtoContract
    }

    /// Returns whether app Connect adapters should start listeners.
    pub const fn app_starts_listener(self) -> bool {
        false
    }

    /// Returns whether HTTP/JSON is the canonical app contract.
    pub const fn http_json_is_canonical(self) -> bool {
        false
    }
}

#[cfg(test)]
#[path = "conventions_tests.rs"]
mod tests;
