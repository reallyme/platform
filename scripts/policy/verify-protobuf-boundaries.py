#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Reject Rust-owned serialized application contracts outside schema adapters."""

from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]

# These are deployment configuration, runtime diagnostics, or upstream protocols,
# not authoritative application records. Exceptions are scoped to individual types.
EXCEPTIONS = {
    "apps/example/src/app/config_document.rs": {"ExampleCustomConfig"},
    "kits/app/src/config/document/model.rs": {"NoAppCustomConfig"},
    "kits/app/src/config/document/raw.rs": {
        "RawAppJsoncConfigDocument",
        "RawCookieConfig",
        "RawCorsConfig",
    },
    "kits/app/src/config/document/service_endpoint.rs": {
        "AppServiceEndpointSourceDocument",
        "AppServiceLocatorDocument",
    },
    "kits/app/src/config/source.rs": {"AppConfigProfile"},
    "kits/app/src/contract/binding.rs": {"AppDependencyBindingKey", "AppDependencyBindingMode"},
    "kits/foundationdb/src/fdb/tenant/reservation_transactions.rs": {
        "TenantLockState",
        "TenantMapEntry",
    },
    "kits/server/src/health/response.rs": {"GrpcServingStatus"},
    "kits/server/src/runtime/phase.rs": {"ServerRuntimePhase"},
    "kits/server/src/tailscale.rs": {"TailscaleServiceResolverConfigDocument"},
    "kits/server/src/transport/ids.rs": {"RequestId", "TraceId"},
    "servers/example/src/config.rs": {
        "RawConnectionLimits",
        "RawExampleServerConfig",
        "RawExternalOriginPolicy",
        "RawTrustedProxyHeaderFamily",
    },
}

# Typesense's service owns these JSON shapes. App-owned search documents must be
# projections of their own protobuf records at the application adapter boundary.
UPSTREAM_JSON_TYPES = {
    "kits/typesense/src/typesense/client.rs": {
        "AliasRequest",
        "CollectionSchemaRequest",
        "CollectionSchemaUpdateRequest",
        "HealthResponse",
    },
    "kits/typesense/src/typesense/client/search.rs": {
        "MultiSearchHit",
        "MultiSearchRequest",
        "MultiSearchRequestItem",
        "MultiSearchResponse",
        "MultiSearchResult",
        "SearchRequest",
        "SearchResultHit",
        "SearchResults",
    },
    "kits/typesense/src/typesense/collection.rs": {
        "CollectionField",
        "CollectionName",
        "CollectionSchema",
    },
    "kits/typesense/src/typesense/document.rs": {"DocumentId"},
    "kits/typesense/src/typesense/field.rs": {"SearchFieldName"},
    "kits/typesense/src/typesense/import.rs": {"RawImportLine"},
    "kits/typesense/src/typesense/schema.rs": {"FieldKind"},
    "kits/typesense/src/typesense/sort.rs": {"SortField"},
}

# Scalar newtypes validate names; HTTP wrappers delegate serialization to their
# generated wire types. New handwritten serializers require explicit review.
SERIALIZERS = {
    "kits/app/src/auth/capability.rs": {"AppCapabilityName"},
    "kits/app/src/auth/permission.rs": {"AppPermissionName"},
    "kits/app/src/config/jsonc/unique_keys.rs": {"UniqueJson"},
    "kits/app/src/contract/name.rs": {"AppContractName"},
    "kits/app/src/error/contract.rs": {"AppErrorCode"},
    "kits/app/src/lifecycle/name.rs": {"AppLifecycleName"},
    "kits/app/src/metadata/app_name.rs": {"AppName"},
    "kits/app/src/metadata/app_version.rs": {"AppVersion"},
    "kits/app/src/metrics/metric_name.rs": {"AppMetricName"},
    "kits/app/src/metrics/namespace.rs": {"AppMetricNamespace"},
    "kits/app/src/ports/port_name.rs": {"AppPortName"},
    "kits/server/src/health/liveness.rs": {"LivenessState"},
    "kits/server/src/health/readiness.rs": {"ReadinessState"},
    "kits/server/src/health/response.rs": {"HealthCheckKind", "HealthResponse", "HealthStatus"},
    "kits/server/src/http/error.rs": {"ErrorCode"},
    "kits/server/src/http/response.rs": {"JsonErrorBody", "JsonErrorEnvelope"},
    "kits/server/src/version/response.rs": {"VersionResponse"},
}

DERIVED_ITEM = re.compile(
    r"#\[derive\((?P<traits>.*?)\)\](?P<attributes>.*?)"
    r"\b(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum)\s+(?P<name>[A-Za-z_]\w*)",
    re.DOTALL,
)
MANUAL_SERIALIZER = re.compile(
    r"\bimpl(?:<[^{}]*>)?\s+(?:::)?(?:serde::)?(?:Serialize|Deserialize(?:<[^{}>]*>)?)\s+for\s+(\w+)"
)


def audit_source(path: str, source: str, schema_names: set[str]) -> list[str]:
    failures = []
    if re.search(r"\b(?:serde_json::)?json\s*!", source):
        failures.append(f"{path}: ad-hoc JSON payloads must use generated protobuf wire types")
    if re.search(r"#\[cfg_attr\([^\]]*derive\([^)]*\b(?:Serialize|Deserialize)\b", source):
        failures.append(f"{path}: conditional serialization requires an explicit schema-policy rule")
    if re.search(r"\b(?:Serialize|Deserialize)\s+as\s+\w+", source):
        failures.append(f"{path}: serialization aliases require an explicit schema-policy rule")
    for item in DERIVED_ITEM.finditer(source):
        if not re.search(r"\b(?:Serialize|Deserialize)\b", item["traits"]):
            continue
        name = item["name"]
        if name in EXCEPTIONS.get(path, set()) | UPSTREAM_JSON_TYPES.get(path, set()):
            continue
        attributes = item["attributes"]
        targets = dict(re.findall(r'\b(into|try_from)\s*=\s*"([\w:]+)"', attributes))
        target = targets.get("into", "")
        generated_target = target.startswith("crate::app_contract::") or re.fullmatch(
            r"(?:crate|reallyme_\w+_contract)::generated::proto::[\w:]+", target
        )
        if (set(targets) != {"into", "try_from"} or target != targets["try_from"]
                or not generated_target or target.rsplit("::", 1)[-1] not in schema_names):
            failures.append(f"{path}: {name} must serialize through its protobuf contract")
    for item in MANUAL_SERIALIZER.finditer(source):
        if item[1] not in SERIALIZERS.get(path, set()):
            failures.append(f"{path}: unreviewed handwritten serializer for {item[1]}")
    if re.search(r'\bAppErrorCode::new\(\s*"', source):
        failures.append(f"{path}: application error codes must come from a protobuf reason catalog")
    return failures


def main() -> int:
    schema_names = set()
    for schema in (ROOT / "apps").rglob("*.proto"):
        schema_names.update(re.findall(r"^\s*(?:message|enum)\s+(\w+)", schema.read_text(), re.MULTILINE))
    failures = []
    for directory in ("apps", "kits", "crates", "servers", "workers"):
        for path in sorted((ROOT / directory).rglob("*.rs")):
            if "generated" in path.parts or path.name.endswith("tests.rs") or "tests" in path.parts:
                continue
            failures.extend(audit_source(path.relative_to(ROOT).as_posix(), path.read_text(), schema_names))
    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
