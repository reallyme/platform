# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Compile deployment documents into typed Serde projections.

The JSONC reader must distinguish missing required values from protobuf
defaults, preserve typed extension slots and enforce port widths at ingress.
"""

from pathlib import Path
import re
import subprocess
import sys

from buf_descriptors import read_descriptor_set

PACKAGE = "reallyme.platform.documents.v1"
HEADER = """// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/documents/v1/documents.proto. Do not edit.

"""
APP = "app"
SERVER = "server"
BINDINGS = {
    "ExampleCustomConfig": ("example", "Debug, Clone, PartialEq, Eq, serde::Deserialize", "pub ", ""),
    "RawExampleServerConfig": ("example-server", "Debug, serde::Deserialize", "", ""),
    "RawConnectionLimits": ("example-server", "Debug, serde::Deserialize", "", ""),
    "RawExternalOriginPolicy": ("example-server", "Debug, serde::Deserialize", "", ""),
    "RawAppJsoncConfigDocument": (APP, "serde::Deserialize", "pub(super) ", "pub(super) "),
    "RawCorsConfig": (APP, "serde::Deserialize", "pub(super) ", "pub(super) "),
    "RawCookieConfig": (APP, "serde::Deserialize", "pub(super) ", "pub(super) "),
    "NoAppCustomConfig": (APP, "Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize", "pub ", ""),
    "AppServiceEndpointSourceDocument": (APP, "Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize", "pub ", "pub "),
    "AppServiceLocatorDocument": (APP, "Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize", "pub ", "pub "),
    "AppDependencyBindingKey": (APP, "Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize", "pub ", ""),
    "TailscaleServiceResolverConfigDocument": (SERVER, "Debug, Clone, Default, PartialEq, Eq, serde::Deserialize", "pub ", "pub "),
    "TenantMapEntry": ("foundationdb", "serde::Deserialize", "", ""),
}
ENUMS = {
    "RawTrustedProxyHeaderFamily": ("example-server", "snake_case", "Debug, serde::Deserialize"),
    "AppConfigProfile": (APP, "snake_case", "Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize"),
    "AppDependencyBindingMode": (APP, "snake_case", "Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize"),
    "TenantLockState": ("foundationdb", "camelCase", "serde::Deserialize, PartialEq, Eq"),
    "GrpcServingStatus": (SERVER, "SCREAMING_SNAKE_CASE", "Debug, Clone, Copy, PartialEq, Eq, serde::Serialize"),
    "ServerRuntimePhase": (SERVER, "snake_case", "Debug, Clone, Copy, PartialEq, Eq, serde::Serialize"),
}


def snake(name):
    return re.sub(r"(?<!^)([A-Z])", r"_\1", name).lower()


def field_type(message, field):
    kind = field["type"]
    name = field["name"]
    if name == "downstream":
        entry, = message["nestedType"]
        key, value = entry["field"]
        if not (entry["options"]["mapEntry"] and key["type"] == "TYPE_STRING"
                and value["typeName"] == "." + PACKAGE + ".AppServiceEndpointSourceDocument"):
            raise ValueError("invalid downstream map")
        return "BTreeMap<String, RawDownstreamEndpointConfig>"
    if kind == "TYPE_UINT64":
        return "usize" if name in ("request_body_limit_bytes", "max_live", "max_per_source") else "u64"
    if kind == "TYPE_STRING" and name == "bind_address":
        return "SocketAddr"
    if kind == "TYPE_STRING":
        return {"source_app": "AppName", "port_name": "AppPortName"}.get(name, "String")
    if kind == "TYPE_UINT32" and name in ("port", "default_port"):
        return "u16"
    if kind in ("TYPE_MESSAGE", "TYPE_ENUM"):
        ref = field["typeName"]
        if ref == ".google.protobuf.Struct" and name == "custom":
            return "TCustom"
        if ref.startswith("." + PACKAGE + "."):
            return ref.split(".")[-1]
    return {"TYPE_BOOL": "bool", "TYPE_INT64": "i64"}[kind]


def render(message):
    name = message["name"]
    doc = f"/// Typed projection of `{name}`.\n"
    if name in ("RequestId", "TraceId"):
        field, = message["field"]
        if field["type"] != "TYPE_STRING" or field["name"] != "uuid" or not field["options"]["debugRedact"]:
            raise ValueError("invalid transport identifier")
        return SERVER, doc + "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]\n#[serde(transparent)]\npub struct " + name + "(Uuid);"
    if "value" in message:
        kit, case, derives = ENUMS[name]
        prefix = snake(name).upper() + "_"
        access = "" if name in ("TenantLockState", "RawTrustedProxyHeaderFamily") else "pub "
        lines = [doc + f"#[derive({derives})]", f'#[serde(rename_all = "{case}")]', f"{access}enum {name} {{"]
        for member in message["value"]:
            label = member["name"]
            if not label.startswith(prefix):
                raise ValueError("invalid enum prefix")
            if not member.get("number"):
                if label != prefix + "UNSPECIFIED":
                    raise ValueError("invalid zero value")
                continue
            variant = "".join(token.title() for token in label[len(prefix):].split("_"))
            lines.extend(["/// " + label[len(prefix):].lower().replace("_", " ") + ".", variant + ","])
    else:
        kit, derives, visibility, access = BINDINGS[name]
        lines = [doc + f"#[derive({derives})]"]
        if name not in ("TenantMapEntry", "AppDependencyBindingKey", "ExampleCustomConfig"):
            lines.append("#[serde(deny_unknown_fields)]")
        generic = "<TCustom>" if name == "RawAppJsoncConfigDocument" else ""
        lines.append(f"{visibility}struct {name}{generic} {{")
        for field in message.get("field", []):
            key = field["name"]
            kind = field_type(message, field)
            lines.append(f"/// Document member `{key}`.")
            if kind == "TCustom":
                lines.append("#[serde(flatten)]")
            if field.get("proto3Optional"):
                lines.append("#[serde(default)]")
                kind = f"Option<{kind}>"
            if field["label"] == "LABEL_REPEATED" and key != "downstream":
                if key != "allowed_origins":
                    lines.append("#[serde(default)]")
                kind = f"Vec<{kind}>"
            lines.append(f"{access}{key}: {kind},")
    lines.append("}")
    if name == "TenantMapEntry":
        lines.extend([
            "impl TenantMapEntry {",
            "fn decode(bytes: &[u8]) -> Result<Self, serde_json::Error> { serde_json::from_slice(bytes) }",
            "}",
        ])
    return kit, "\n".join(lines)


# Validated views preserve the same field inventory while replacing raw
# values with bounded types and resolving defaults in the adapter.
VALIDATED = {
    "RawConnectionLimits": ("ConnectionLimitConfig", {
        "max_live": "RuntimeConcurrencyLimit", "max_per_source": "RuntimeConcurrencyLimit",
    }),
    "RawExternalOriginPolicy": ("ExternalOriginPolicyConfig", {
        "header_family": "TrustedProxyHeaderFamily", "trusted_forwarded_host": "bool",
        "trusted_forwarded_proto": "bool", "require_https_external_scheme": "bool",
        "strict_forwarded_header_consistency": "bool", "strip_raw_proxy_headers": "bool",
    }),
    "TailscaleServiceResolverConfigDocument": ("TailscaleServiceResolverConfig", {
        "dns_suffix": "String", "default_scheme": "AppServiceEndpointScheme", "default_port": "u16",
    }),
    "RawCookieConfig": ("AppCookieConfig", {
        "secure": "bool", "domain": "Option<AppCookieDomain>", "same_site_policy": "AppCookieSameSitePolicy",
    }),
    "RawAppJsoncConfigDocument": ("AppJsoncConfigDocument", {
        "public_base_url": "Option<AppBaseUrl>", "cors": "AppCorsConfig", "cookies": "Option<AppCookieConfig>",
        "reflection_enabled": "bool", "downstream": "AppDownstreamConfig", "custom": "TCustom",
    }),
}


def app_config_accessors(message, members):
    # Optional document fields must remain optional after validation. Borrow
    # their contents so reading a configuration never requires TCustom: Clone.
    docs = {
        "public_base_url": "Returns the optional public base URL.",
        "cors": "Returns CORS config.",
        "cookies": "Returns optional cookie/session transport config.",
        "reflection_enabled": "Returns whether reflection is requested.",
        "downstream": "Returns downstream endpoint config.",
        "custom": "Returns app-specific custom config.",
    }
    lines = ["impl<TCustom> AppJsoncConfigDocument<TCustom> {"]
    for field in message["field"]:
        key = field["name"]
        ty = members[key]
        option = re.fullmatch(r"Option<([A-Za-z][A-Za-z0-9_]*)>", ty)
        if bool(option) != field.get("proto3Optional", False):
            raise ValueError("incompatible validated config optionality")
        if option:
            result, body = f"Option<&{option[1]}>", f"self.{key}.as_ref()"
        elif ty == "bool":
            result, body = ty, f"self.{key}"
        else:
            result, body = f"&{ty}", f"&self.{key}"
        lines.extend([f"/// {docs[key]}", f"pub const fn {key}(&self) -> {result} {{ {body} }}"])
    return [*lines, "}"]


def validated_view(message):
    name, members = VALIDATED[message["name"]]
    fields = [field["name"] for field in message["field"]]
    if fields != list(members):
        raise ValueError("incomplete validated config projection")
    generic = "<TCustom>" if "custom" in members else ""
    copy = "Copy, " if name in ("ConnectionLimitConfig", "ExternalOriginPolicyConfig") else ""
    visibility = "" if name == "TailscaleServiceResolverConfig" else "pub "
    lines = [f"/// Validated configuration derived from `{message['name']}`.",
             f"#[derive(Debug, Clone, {copy}PartialEq, Eq)]", f"{visibility}struct {name}{generic} {{"]
    lines.extend(f"{key}: {members[key]}," for key in fields)
    lines.append("}")
    if name == "AppJsoncConfigDocument":
        lines.extend(app_config_accessors(message, members))
    return name, "\n".join(lines)


def preflight_codec(message):
    # The writer and verifier must agree on the exact serialized bytes. A
    # parse/stringify round trip also rejects duplicate keys and lossy numbers.
    fields = message["field"]
    names = [field["name"] for field in fields]
    if names != ["schema", "repository", "workflow", "run_id", "run_attempt", "release_sha", "version"]:
        raise ValueError("unexpected preflight artifact layout")
    checks = []
    for number, field in enumerate(fields, 1):
        name = field["name"]
        kind = {"run_id": "TYPE_UINT64", "run_attempt": "TYPE_UINT32"}.get(name, "TYPE_STRING")
        if (field["jsonName"] != name or field["type"] != kind or field["number"] != number
                or field["label"] != "LABEL_OPTIONAL"):
            raise ValueError("invalid preflight field")
        if kind == "TYPE_STRING":
            checks.append(f'typeof value.{name} === "string"')
        else:
            checks.extend([f"Number.isSafeInteger(value.{name})", f"value.{name} > 0"])
            if kind == "TYPE_UINT32":
                checks.append(f"value.{name} <= 0xffff_ffff")
    keys = ", ".join(f'"{name}"' for name in names)
    return HEADER + """const keys = Object.freeze([""" + keys + """]);

export const validPreflight = (value) =>
  value !== null && typeof value === "object" && !Array.isArray(value) &&
  Object.keys(value).length === keys.length && keys.every((key) => Object.hasOwn(value, key)) &&
  """ + " &&\n  ".join(checks) + """;

export const encodePreflight = (value) =>
  validPreflight(value) ? JSON.stringify(value, keys, 2) + "\\n" : undefined;

export const decodePreflight = (contents) => {
  if (typeof contents !== "string") return undefined;
  try {
    const value = JSON.parse(contents);
    return encodePreflight(value) === contents ? value : undefined;
  } catch {
    return undefined;
  }
};
"""


PROVIDERS = {
    "CargoMetadata", "CargoPackage", "CargoDependency", "GithubWorkflow",
    "GithubWorkflowRuns", "GithubWorkflowRun", "GithubRef", "GithubObject",
}


def provider_check(field):
    key = field["jsonName"]
    if key != field["name"] or not re.fullmatch("[a-z][a-z0-9_]*", key):
        raise ValueError("unexpected provider field name")
    value = "value." + key
    repeated = field["label"] == "LABEL_REPEATED"
    target = "item" if repeated else value
    kind = field["type"]
    if kind == "TYPE_STRING":
        check = f'typeof {target} === "string"'
    elif kind in ("TYPE_UINT32", "TYPE_UINT64"):
        check = f"Number.isSafeInteger({target}) && {target} > 0"
        if kind == "TYPE_UINT32":
            check += f" && {target} <= 0xffff_ffff"
    elif kind == "TYPE_MESSAGE":
        child = field["typeName"].removeprefix("." + PACKAGE + ".")
        if child not in PROVIDERS:
            raise ValueError("unknown provider message")
        check = f"valid{child}({target})"
    else:
        raise ValueError("unsupported provider metadata type")
    if repeated:
        return f"Array.isArray({value}) && {value}.every((item) => {check})"
    if field.get("proto3Optional"):
        # Null marks a local Cargo dependency or a pending GitHub run.
        # Missing source information must never bypass dependency ordering.
        if key in ("source", "conclusion"):
            return f"({value} === null || {check})"
        return f"({value} === undefined || {value} === null || {check})"
    return check


def provider_codecs(records):
    lines = [HEADER.rstrip(), """
const record = (value) => value !== null && typeof value === "object" && !Array.isArray(value);

function decode(contents, validate) {
  if (typeof contents !== "string") return undefined;
  try {
    const value = JSON.parse(contents);
    return validate(value) ? value : undefined;
  } catch {
    return undefined;
  }
}
"""]
    for message in records:
        name = message["name"]
        if name not in PROVIDERS:
            continue
        checks = [provider_check(field) for field in message["field"]]
        lines.append(f'function valid{name}(value) {{\n  return record(value) &&\n    ' +
                     " &&\n    ".join(checks) + ";\n}\n")
    for name in ["CargoMetadata", "GithubWorkflow", "GithubWorkflowRuns", "GithubWorkflowRun", "GithubRef"]:
        lines.append(f"export const decode{name} = (contents) => decode(contents, valid{name});")
    return "\n".join(lines) + "\n"


def main():
    root = Path(__file__).resolve().parents[2]
    schema, = read_descriptor_set(sys.stdin.buffer)["file"]
    if schema["package"] != PACKAGE:
        raise ValueError("unexpected deployment schema")
    records = schema["messageType"] + schema["enumType"]
    if {item["name"] for item in records} != set(BINDINGS) | set(ENUMS) | PROVIDERS | {
        "RequestId", "TraceId", "CratesPreflight",
    }:
        raise ValueError("incomplete deployment schema")
    release = root / "scripts/release/generated"
    release.mkdir(parents=True, exist_ok=True)
    (release / "providers.mjs").write_text(provider_codecs(records), encoding="utf-8")
    for message in records:
        if message["name"] in PROVIDERS:
            continue
        if message["name"] == "CratesPreflight":
            (release / "preflight.mjs").write_text(preflight_codec(message), encoding="utf-8")
            continue
        kit, source = render(message)
        views = [(message["name"], source)]
        if message["name"] in VALIDATED:
            views.append(validated_view(message))
        target = {"example": "apps/example/contract", "example-server": "servers/example"}.get(kit, "kits/" + kit)
        output = root / target / "src/generated/documents"
        output.mkdir(parents=True, exist_ok=True)
        for name, source in views:
            if name in ("ConnectionLimitConfig", "ExternalOriginPolicyConfig"):
                output = root / "kits/server/src/generated/documents"
                output.mkdir(parents=True, exist_ok=True)
            result = subprocess.run(["rustfmt", "--edition", "2024", "--emit", "stdout"],
                                    input=HEADER + source, text=True, stdout=subprocess.PIPE, check=True)
            (output / (snake(name) + ".rs")).write_text(result.stdout, encoding="utf-8")


if __name__ == "__main__":
    main()
