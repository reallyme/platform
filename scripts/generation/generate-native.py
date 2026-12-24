# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Generate native projections with restricted ownership and validated fields.

The native layer must not expose protobuf default constructors for validated
inputs or clone secret headers into general-purpose wire messages.
"""

from pathlib import Path
import re
import subprocess
import sys

from buf_descriptors import read_descriptor_set

import http_views

ROOT = Path(__file__).resolve().parents[2]
NATIVE = "reallyme.platform.native.v1"
HTTP = "reallyme.platform.http.v1"
EXAMPLE = "reallyme.example.v1"
COPY = "Debug, Clone, Copy, PartialEq, Eq"
CLONE = "Debug, Clone, PartialEq, Eq"
WIPE = "Zeroize, ZeroizeOnDrop"
APP = "kits/app"
SERVER = "kits/server"
S3 = "kits/s3"
HELLO = "apps/example/contract"

# The native domain is narrower than the wire domain. In particular the HTTP
# error builder accepts a single detail and limits strings to public constants.
VIEWS = {
    (NATIVE, "FdbConfigInput"): ("kits/foundationdb", "Clone, PartialEq, Eq"),
    (NATIVE, "ValkeyConfigInput"): ("kits/valkey", None),
    (NATIVE, "PostgresConfigInput"): ("kits/postgres", None),
    (NATIVE, "JetStreamPublisherConfigInput"): ("kits/nats", CLONE),
    (NATIVE, "JetStreamConsumerConfigInput"): ("kits/nats", CLONE),
    (NATIVE, "HttpsMethod"): (APP, COPY),
    (NATIVE, "HttpsExchangeLimits"): (APP, COPY),
    (NATIVE, "CapturedResponseHeader"): (APP, COPY),
    (NATIVE, "BoundedHttpsRequest"): (APP, None),
    (NATIVE, "BoundedHttpsResponse"): (APP, WIPE),
    (NATIVE, "S3SignedMethod"): (S3, COPY + ", Hash"),
    (NATIVE, "S3PutObjectRequest"): (S3, "Clone, " + WIPE),
    (NATIVE, "S3SignedRequest"): (S3, None),
    (NATIVE, "JsonErrorResponse"): (SERVER, CLONE),
    (HTTP, "HealthResponse"): (SERVER, COPY),
    (HTTP, "VersionResponse"): (SERVER, CLONE),
    (HTTP, "HttpErrorBody"): (SERVER, CLONE),
    (HTTP, "HttpErrorEnvelope"): (SERVER, CLONE),
    (EXAMPLE, "HelloRequest"): (HELLO, COPY + ", Default"),
    (EXAMPLE, "HelloResponse"): (HELLO, COPY),
}

NAMES = {"HttpErrorBody": "JsonErrorBody", "HttpErrorEnvelope": "JsonErrorEnvelope"}
DOMAIN = {
    "object_key": "S3ObjectKey",
    "object_url": "Url",
    "authorization": "Zeroizing<String>",
    "session_token": "&'a secrecy::SecretString",
    "request_id": "RequestId",
    "message": "&'static str",
    "target": "&'a str",
    "name": "&'static str",
    "service_version": "&'static str",
}
TYPES = {
    f".{NATIVE}.JetStreamPublisherConfigInput.TlsPolicy": "JetStreamTlsPolicy",
    f".{NATIVE}.JetStreamDeliveryStart": "DeliverPolicy",
    f".{NATIVE}.JetStreamConsumerConfigInput.Replay": "ReplayPolicy",
    f".{NATIVE}.ValkeyConfigInput.TransportSecurity": "ValkeyTransportSecurity",
    f".{NATIVE}.ValkeyTrustRoots": "ValkeyTlsTrust",
    f".{NATIVE}.PostgresConfigInput.TransportSecurity": "PostgresTransportSecurity",
    f".{NATIVE}.PostgresTrustRoots": "PostgresTlsTrust",
    "TYPE_BOOL": "bool",
    "TYPE_INT64": "i64",
    "TYPE_INT32": "i32",
    ".google.protobuf.Duration": "Duration",
    ".google.protobuf.Value": "Option<&'static str>",
    f".{HTTP}.HealthKind": "HealthCheckKind",
    f".{HTTP}.HttpErrorCode": "ErrorCode",
    f".{NATIVE}.HttpsMethod": "Method",
    "TYPE_UINT64": "usize",
    "TYPE_UINT32": "u16",
    "TYPE_BYTES": "Vec<u8>",
}


def snake(name):
    return re.sub(r"(?<!^)([A-Z])", r"_\1", name).lower()


def field_type(owner, field):
    key = field["name"]
    proto = field.get("typeName", field["type"])
    if field["label"] == "LABEL_REPEATED":
        if proto != f".{HTTP}.ErrorDetail":
            raise ValueError("unsupported repeated member")
        return "Option<(String, Vec<u8>)>"
    if key in ("password", "username", "connection_uri"):
        if proto != "TYPE_STRING" or not field.get("options", {}).get("debugRedact"):
            raise ValueError("connector credentials require redacted string storage")
        kind = "SecretString"
    elif proto == "TYPE_UINT32" and owner.endswith("ConfigInput") and key != "port":
        kind = "u32"
    elif proto == "TYPE_UINT64" and key.endswith("_millis"):
        kind = "u64"
    elif proto == "TYPE_STRING" and owner.startswith("JetStream"):
        kind = "&'a str"
    elif proto == "TYPE_STRING":
        kind = DOMAIN.get(key, "String")
        if owner == "BoundedHttpsRequest" and key in ("accept", "content_type"):
            kind = "&'static str"
    elif proto == "TYPE_BYTES" and owner == "BoundedHttpsRequest":
        kind = "&'a [u8]"
    elif proto == "TYPE_UINT32" and key == "status":
        kind = "StatusCode"
    elif proto in TYPES:
        kind = TYPES[proto]
    elif proto.startswith((f".{NATIVE}.", f".{HTTP}.")):
        name = proto.split(".")[-1]
        kind = NAMES.get(name, name)
    else:
        raise ValueError("unsupported member")
    if field.get("proto3Optional") and owner != "VersionResponse":
        kind = f"Option<{kind}>"
    return kind


def render(package, record):
    source = record["name"]
    target, derives = VIEWS[(package, source)]
    name = NAMES.get(source, source)
    lines = [
        "// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited",
        "// SPDX-License-Identifier: MIT OR Apache-2.0",
        "",
        f"// Generated from {package}.{source}. Do not edit.",
        "",
        f"/// Validated native view of `{source}`.",
    ]
    if derives:
        lines.append(f"#[derive({derives})]")
    if "value" in record:
        lines.append(f"pub enum {name} {{")
        prefix = snake(name).upper() + "_"
        for value in record["value"]:
            label = value["name"]
            if not label.startswith(prefix):
                raise ValueError("wrong enum prefix")
            if not value.get("number"):
                if label != prefix + "UNSPECIFIED":
                    raise ValueError("invalid zero value")
                continue
            words = label[len(prefix):].split("_")
            lines.extend(["/// " + " ".join(words).capitalize() + ".",
                          "".join(word.title() for word in words) + ","])
    elif not record.get("field"):
        lines.append(f"pub struct {name};")
        return target, name, "\n".join(lines)
    else:
        lifetime = "<'a>" if name.startswith("JetStream") or name in ("BoundedHttpsRequest", "S3SignedRequest") else ""
        access = {"BoundedHttpsRequest": "pub(super) ", "HealthResponse": "pub ",
                  "VersionResponse": "pub(super) "}.get(name, "")
        if name.endswith("ConfigInput"):
            access = "pub "
        lines.append(f"pub struct {name}{lifetime} {{")
        for field in record["field"]:
            key = field["name"]
            if key == "object_key":
                lines.append("#[zeroize(skip)]")
            if access:
                lines.append(f"/// {key.replace('_', ' ').capitalize()}.")
            if name == "HelloResponse" and key == "message":
                key = "body"
            if name == "JsonErrorBody" and key == "details":
                key = "detail"
            lines.append(f"{access}{key}: {field_type(name, field)},")
    source_text = "\n".join([*lines, "}"])
    if package == HTTP:
        source_text += http_views.message_codec(name, record)
    return target, name, source_text


# These choices use the connector's existing native policy types. Reject a
# schema change that would silently discard a new choice or expose trust data.
POLICY_CHOICES = {
    "PostgresTrustRoots": ("native_roots", "custom_root_certificate"),
    "ValkeyTrustRoots": ("web_pki_roots", "custom_root_certificate"),
    "JetStreamDeliveryStart": ("all", "last", "new_messages", "start_sequence", "start_time", "last_per_subject"),
}


def validate_policy(record):
    expected = POLICY_CHOICES[record["name"]]
    if len(record.get("oneofDecl", [])) != 1 or len(record["field"]) != len(expected):
        raise ValueError("unsupported connector policy")
    for number, (field, name) in enumerate(zip(record["field"], expected, strict=True), start=1):
        kind = {"custom_root_certificate": "TYPE_STRING", "start_sequence": "TYPE_UINT64",
                "start_time": ".google.protobuf.Timestamp"}.get(name, "TYPE_BOOL")
        if (field["name"] != name or field["number"] != number or field.get("oneofIndex") != 0
                or field.get("typeName", field["type"]) != kind):
            raise ValueError("unsupported connector policy field")
        if name == "custom_root_certificate" and not field.get("options", {}).get("debugRedact"):
            raise ValueError("custom trust roots must be redacted")


APP_SCHEMA = "reallyme.platform.app.v1"
# A scalar projection must remain compatible with every message that uses it.
APP_STRINGS = {
    "AppMetricName": [("AppMetricDescriptor", "name", 1)],
    "AppPortName": [("AppDependencyBindingKey", "port_name", 2)],
    "AppContractName": [("AppContractDescriptor", "name", 1)],
    "AppErrorCode": [("AppErrorContract", "code", 1)],
    "AppName": [("AppMetadata", "name", 1), ("AppDependency", "app_name", 1)],
    "AppVersion": [("AppMetadata", "version", 2)],
    "AppMetricNamespace": [("AppDescriptor", "metric_namespace", 3)],
    "AppLifecycleName": [(f"App{kind}Descriptor", "name", 1)
                         for kind in ("StartupCheck", "BackgroundTask", "CleanupHook")],
    "AppPermissionName": [("AppPermission", "name", 1)],
    "AppCapabilityName": [("AppCapability", "name", 1)],
}


def render_app_string(view, fields, records):
    for message, key, number in fields:
        package = {"AppMetricDescriptor": NATIVE, "AppContractDescriptor": NATIVE,
                   "AppDependencyBindingKey": "reallyme.platform.documents.v1"}.get(message, APP_SCHEMA)
        record = records[package, message]
        field, = (item for item in record["field"] if item["name"] == key)
        if (field["number"] != number or field["type"] != "TYPE_STRING"
                or field["label"] != "LABEL_OPTIONAL" or "oneofIndex" in field
                or field.get("proto3Optional") or field.get("options", {}).get("debugRedact")):
            raise ValueError("incompatible app string projection")
    message, key, _ = fields[0]
    declaration = ""
    if view == "AppErrorCode":
        declaration = """/// Stable, low-cardinality code from an app-owned protobuf reason catalog.
/// Codes must be safe to expose in public transport errors.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AppErrorCode(String);
"""
    source = f"""// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from {package}.{message}.{key}. Do not edit.

{declaration}
impl serde::Serialize for {view} {{
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {{
        serializer.serialize_str(self.as_str())
    }}
}}

impl<'de> serde::Deserialize<'de> for {view} {{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {{
        let value = <String as serde::Deserialize>::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }}
}}
"""
    if message in ("AppPermission", "AppCapability"):
        if len(records[APP_SCHEMA, message]["field"]) != 1:
            raise ValueError("unexpected authorization fields")
        source += f"""
/// Validated native view of `{message}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(into = "crate::app_contract::{message}", try_from = "crate::app_contract::{message}")]
pub struct {message} {{
    {key}: {view},
}}
"""
    return source


def schema_docs(schema):
    # Descriptor paths distinguish similarly named nested declarations.
    locations = {tuple(item["path"]): item["leadingComments"].strip()
                 for item in schema.get("sourceCodeInfo", {}).get("location", []) if "leadingComments" in item}
    for kind, section in ((4, "messageType"), (5, "enumType")):
        for index, item in enumerate(schema.get(section, [])):
            item["docs"] = locations.get((kind, index), "")
            for position, value in enumerate(item.get("value", [])):
                value["docs"] = locations.get((kind, index, 2, position), "")


def rust_docs(record, fallback):
    return "\n".join(("/// " + line.strip()).rstrip() for line in (record.get("docs") or fallback).splitlines())


def app_member(package, owner, field):
    key = field["name"]
    if "oneofIndex" in field or field.get("options", {}).get("debugRedact"):
        raise ValueError("unsupported app member")
    if field["type"] == "TYPE_STRING":
        scalar = next((name for name, members in APP_STRINGS.items()
                       if (owner, key, field["number"]) in members), None)
        if scalar:
            return scalar
        if (owner, key) == ("AppConfigSource", "name"):
            return "String"
        if (owner, key) in (("AppHttpRouteContract", "route_template"), ("AppContractDescriptor", "proto_package"),
                            ("AppContractService", "service_name")):
            return "&'static str"
        raise ValueError("unclassified app string")
    if field["type"] not in ("TYPE_MESSAGE", "TYPE_ENUM") or not field["typeName"].startswith(f".{package}."):
        raise ValueError("unsupported app field type")
    kind = field["typeName"].split(".")[-1]
    if field["label"] == "LABEL_REPEATED":
        return f"&'static [{kind}]" if owner == "AppContractDescriptor" else f"Vec<{kind}>"
    return f"Option<{kind}>" if (owner, key) == ("AppDescriptor", "config_source") else kind


def render_app(package, record):
    name = record["name"]
    enum = "value" in record
    derives = COPY if enum or name in ("AppHealthContribution", "AppHttpRouteContract", "AppContractService") else CLONE
    if name == "AppConfigSource":
        derives = "Clone, PartialEq, Eq"
    default = name.startswith("Connect")
    if default:
        derives += ", Default"
    if package == APP_SCHEMA:
        derives += ", serde::Serialize, serde::Deserialize"
    lines = [
        "// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited",
        "// SPDX-License-Identifier: MIT OR Apache-2.0",
        "",
        f"// Generated from {package}.{name}. Do not edit.",
        "",
        rust_docs(record, f"Validated native view of `{name}`."),
        f"#[derive({derives})]",
    ]
    if package == APP_SCHEMA:
        wire = "crate::app_contract::" + name
        lines.append(f'#[serde(into = "{wire}", try_from = "{wire}")]')
    if enum:
        lines.append(f"pub enum {name} {{")
        prefix = snake(name).upper() + "_"
        if default and len(record["value"]) != 2:
            raise ValueError("ambiguous Connect convention")
        for member in record["value"]:
            label = member["name"]
            if not member["number"]:
                if label != prefix + "UNSPECIFIED":
                    raise ValueError("invalid app enum default")
                continue
            if package == NATIVE and not label.startswith(prefix):
                raise ValueError("invalid app enum prefix")
            variant = "".join(word.title() for word in label.removeprefix(prefix).split("_"))
            lines.append(rust_docs(member, variant + "."))
            if default:
                lines.append("#[default]")
            lines.append(variant + ",")
    else:
        lines.append(f"pub struct {name} {{")
        for field in record["field"]:
            lines.append(f'{field["name"]}: {app_member(package, name, field)},')
    return "\n".join([*lines, "}"])


def main():
    records = {}
    for descriptor in sys.argv[1:]:
        with Path(descriptor).open("rb") as stream:
            schemas = read_descriptor_set(stream)["file"]
        for schema in schemas:
            schema_docs(schema)
            for item in schema.get("messageType", []) + schema.get("enumType", []):
                key = schema["package"], item["name"]
                if key in records:
                    raise ValueError("duplicate protobuf type")
                records[key] = item
    expected = {name for package, name in VIEWS if package == NATIVE} | set(POLICY_CHOICES)
    conventions = {name for package, name in records if package == NATIVE and name.startswith(("Connect", "App"))}
    if {name for package, name in records if package == NATIVE} != expected | conventions:
        raise ValueError("incomplete native projection")
    for name in POLICY_CHOICES:
        validate_policy(records[NATIVE, name])
    # Validate all projections before replacing any generated source.
    views = [render(package, records[package, name]) for package, name in VIEWS]
    for view, fields in APP_STRINGS.items():
        views.append((APP, view, render_app_string(view, fields, records)))
    for (package, name), record in records.items():
        if package == APP_SCHEMA and name not in ("AppCapability", "AppPermission"):
            views.append((APP, name, render_app(package, record)))
        if package == NATIVE and name in conventions and name != "AppMetricDescriptor":
            views.append((APP, name, render_app(package, record)))
    mcp = "reallyme.platform.mcp.v1"
    views.append(("kits/mcp", "InspectionCodec", http_views.inspection_codec(records)))
    views.append((SERVER, "IntrospectionCodec", http_views.introspection_codec(
        records[mcp, "TokenIntrospectionRequest"], records[mcp, "TokenIntrospection"])))
    for wire in http_views.ENUMS:
        name, source = http_views.enum_view(records[HTTP, wire], rust_docs)
        views.append((SERVER, name, source))
    for target, view, source in views:
        output = ROOT / target / "src/generated/native"
        output.mkdir(parents=True, exist_ok=True)
        result = subprocess.run(["rustfmt", "--edition", "2024", "--emit", "stdout"],
                                input=source, text=True, stdout=subprocess.PIPE, check=True)
        (output / (snake(view) + ".rs")).write_text(result.stdout, encoding="utf-8")


if __name__ == "__main__":
    main()
