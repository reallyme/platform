// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use buffa::Message as _;

use crate::app_contract as wire;
use crate::{
    AppAdapterKind, AppBackgroundTaskDescriptor, AppCapability, AppCapabilityName,
    AppCleanupHookDescriptor, AppConfigFormat, AppConfigSource, AppDependency, AppDescriptor,
    AppErrorCategory, AppErrorCode, AppErrorContract, AppErrorRetryDisposition,
    AppHealthContribution, AppHealthStatus, AppLifecycleName, AppMetadata, AppMetricNamespace,
    AppName, AppPermission, AppPermissionName, AppRegistration, AppStartupCheckDescriptor,
    AppVersion,
};

fn metadata() -> AppMetadata {
    AppMetadata::new(
        AppName::new("example").expect("valid fixture"),
        AppVersion::new("0.4.0").expect("valid fixture"),
    )
}

#[test]
fn descriptors_round_trip_through_protobuf_and_protojson() {
    let domain = AppDescriptor::new(
        metadata(),
        AppMetricNamespace::new("example").expect("valid fixture"),
    )
    .with_config_source(
        AppConfigSource::new(AppConfigFormat::Jsonc, "local.jsonc").expect("fixture"),
    )
    .with_dependency(AppDependency::new(
        AppName::new("downstream").expect("fixture"),
    ))
    .with_permission(AppPermission::new(
        AppPermissionName::new("example.read").expect("fixture"),
    ))
    .with_capability(AppCapability::new(
        AppCapabilityName::new("http").expect("fixture"),
    ))
    .with_adapter(AppAdapterKind::Http)
    .with_startup_check(AppStartupCheckDescriptor::new(
        AppLifecycleName::new("startup").expect("fixture"),
    ))
    .with_background_task(AppBackgroundTaskDescriptor::new(
        AppLifecycleName::new("refresh").expect("fixture"),
    ))
    .with_cleanup_hook(AppCleanupHookDescriptor::new(
        AppLifecycleName::new("cleanup").expect("fixture"),
    ));
    let message = wire::AppDescriptor::from(domain.clone());
    let encoded = message.try_encode_to_vec().expect("bounded fixture");
    let decoded = wire::AppDescriptor::decode(&mut encoded.as_slice()).expect("protobuf");
    assert_eq!(AppDescriptor::try_from(decoded).expect("domain"), domain);
    let json = serde_json::to_value(&domain).expect("JSON");
    assert_eq!(json, serde_json::to_value(message).expect("wire JSON"));
    assert_eq!(
        serde_json::from_value::<AppDescriptor>(json).expect("domain JSON"),
        domain
    );
}

#[test]
fn registration_and_error_contracts_use_generated_wire_shapes() {
    let registration = AppRegistration::new(metadata()).with_dependency(AppDependency::new(
        AppName::new("downstream").expect("fixture"),
    ));
    let encoded = serde_json::to_value(&registration).expect("JSON");
    assert_eq!(
        encoded,
        serde_json::to_value(wire::AppRegistration::from(registration.clone())).expect("wire")
    );
    assert_eq!(
        serde_json::from_value::<AppRegistration>(encoded).expect("decode"),
        registration
    );

    let error = AppErrorContract::new(
        AppErrorCode::new("hello_disabled").expect("fixture"),
        AppErrorCategory::PermissionDenied,
        AppErrorRetryDisposition::NotRetryable,
    );
    let json = serde_json::to_value(&error).expect("JSON");
    assert_eq!(
        json,
        serde_json::json!({
            "code": "hello_disabled", "category": "permission_denied", "retry": "not_retryable"
        })
    );
    assert_eq!(
        serde_json::from_value::<AppErrorContract>(json).expect("decode"),
        error
    );
}

#[test]
fn legacy_metadata_json_remains_readable() {
    let legacy = serde_json::json!({
        "metadata": {"name": "example", "version": "0.4.0"},
        "config_source": null, "metric_namespace": "example",
        "dependencies": [], "permissions": [], "capabilities": [], "adapters": [],
        "startup_checks": [], "background_tasks": [], "cleanup_hooks": []
    });
    let value: AppDescriptor = serde_json::from_value(legacy).expect("legacy input");
    assert_eq!(value.metadata(), &metadata());
    assert!(value.dependencies().is_empty());
}

#[test]
fn malformed_or_unvalidated_contract_values_are_rejected() {
    for json in [
        serde_json::json!({}),
        serde_json::json!({"metadata": {}, "metric_namespace": "example"}),
        serde_json::json!({"metadata": {"name": "bad name", "version": "0.4.0"}, "metric_namespace": "example"}),
        serde_json::json!({"metadata": {"name": "example", "version": "0.4.0"}, "metric_namespace": "example", "adapters": [999]}),
        serde_json::json!({"metadata": {"name": "example", "version": "0.4.0"}, "metric_namespace": "example", "extra": true}),
        serde_json::json!({"metadata": {"name": "x".repeat(64), "version": "0.4.0"}, "metric_namespace": "example"}),
    ] {
        assert!(serde_json::from_value::<AppDescriptor>(json).is_err());
    }
    for category in [0, 999] {
        let json = serde_json::json!({"code": "known", "category": category, "retry": "retryable"});
        assert!(serde_json::from_value::<AppErrorContract>(json).is_err());
    }
    assert!(AppDescriptor::try_from(wire::AppDescriptor::default()).is_err());
    assert!(AppHealthContribution::try_from(wire::AppHealthContribution::default()).is_err());
}

#[test]
fn domain_enum_mappings_retain_the_generated_spellings() {
    for value in [
        AppAdapterKind::Core,
        AppAdapterKind::Http,
        AppAdapterKind::Grpc,
        AppAdapterKind::ConnectRpc,
        AppAdapterKind::Server,
        AppAdapterKind::Worker,
    ] {
        let wire = wire::AppAdapterKind::from(value);
        assert_eq!(AppAdapterKind::try_from(wire).expect("known enum"), value);
        assert_eq!(
            serde_json::to_value(value).expect("JSON"),
            serde_json::to_value(wire).expect("JSON")
        );
    }
    for status in [
        AppHealthStatus::Ready,
        AppHealthStatus::NotReady,
        AppHealthStatus::Unknown,
    ] {
        let value = AppHealthContribution::new(status);
        assert_eq!(
            AppHealthContribution::try_from(wire::AppHealthContribution::from(value))
                .expect("domain"),
            value
        );
    }
    for category in [
        AppErrorCategory::InvalidRequest,
        AppErrorCategory::Unauthenticated,
        AppErrorCategory::PermissionDenied,
        AppErrorCategory::NotFound,
        AppErrorCategory::Conflict,
        AppErrorCategory::ResourceExhausted,
        AppErrorCategory::Unavailable,
        AppErrorCategory::DeadlineExceeded,
        AppErrorCategory::Internal,
    ] {
        assert_eq!(
            AppErrorCategory::try_from(wire::AppErrorCategory::from(category)).expect("enum"),
            category
        );
    }
}

fn check_string_projection<T: serde::de::DeserializeOwned + serde::Serialize>(json: &str) {
    let value = serde_json::from_str::<T>(json).expect("valid string fixture");
    assert_eq!(
        serde_json::to_string(&value).expect("string encoding"),
        json
    );
    for invalid in [r#""""#, r#""invalid value""#, "null", "42", "{}", "[]"] {
        assert!(serde_json::from_str::<T>(invalid).is_err());
    }
    let oversized = serde_json::to_string(&"a".repeat(4096)).expect("oversized fixture");
    assert!(serde_json::from_str::<T>(&oversized).is_err());
}

#[test]
fn projected_strings_preserve_scalar_json_and_validate_on_decode() {
    check_string_projection::<crate::AppPortName>(r#""storage""#);
    check_string_projection::<crate::AppMetricName>(r#""request_count""#);
    check_string_projection::<crate::AppContractName>(r#""example-contract""#);
    check_string_projection::<AppErrorCode>(r#""request.invalid""#);
    check_string_projection::<AppName>(r#""example""#);
    check_string_projection::<AppVersion>(r#""1.2.3""#);
    check_string_projection::<AppLifecycleName>(r#""startup""#);
    check_string_projection::<AppMetricNamespace>(r#""example_api""#);
    check_string_projection::<AppCapabilityName>(r#""connect_rpc""#);
    check_string_projection::<AppPermissionName>(r#""example.read""#);
}
