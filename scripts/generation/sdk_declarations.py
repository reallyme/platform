# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Validate native declaration metadata and render Rust records and constants."""

import re

DERIVES = {
    "Debug", "Clone", "Copy", "PartialEq", "Eq", "PartialOrd", "Ord", "Hash", "Default",
    "Error", "thiserror::Error", "Zeroize", "ZeroizeOnDrop", "serde::Serialize", "serde::Deserialize",
}


def identifier(value):
    if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", value):
        raise ValueError("invalid native identifier")
    return value


def expression(value):
    # Accept named types, references, fixed arrays and trait bounds. No
    # attributes, macros, substitutions, declarations or executable blocks.
    if not value or len(value) > 512 or not re.fullmatch(r"[a-zA-Z0-9_<>:,.' &+?=;()\[\]-]+", value):
        raise ValueError("invalid native type")
    array = r"\[[a-zA-Z0-9_]+; (?:[0-9][0-9_]*|[A-Z][A-Z0-9_]*)\]"
    if ";" in re.sub(array, "", value):
        raise ValueError("invalid native array")
    if re.search(r"\b(?:unsafe|extern|static mut|pub|mod|return|use|fn|impl\s+impl)\b", value):
        raise ValueError("invalid native keyword")
    return value


def optional(item, key, prefix=""):
    if key == "constraints":
        bounds = item.get(key, [])
        return prefix + ", ".join(expression(bound) for bound in bounds) if bounds else ""
    return prefix + expression(item[key]) if key in item else ""


def error_text(item, text):
    # Error messages may identify the policy and its fixed bounds. Never
    # interpolate the rejected value, tenant identifier or arbitrary payload.
    fields = {}
    for index, field in enumerate(item.get("fields", [])):
        key = field.get("name", str(index))
        if key in fields:
            raise ValueError("duplicate diagnostic field")
        fields[key] = field["rustType"]
    # Display and Debug have separate approvals. In particular, tenant errors
    # carry a typed identifier but their Display implementations omit it.
    permitted = {
        "reason": {
            "ConfigErrorReason", "ErrorReason", "FdbHealthErrorReason", "FdbQueryErrorReason",
            "FdbSetupErrorReason", "FoundationDbTenantNameErrorReason", "HttpsTransportErrorReason",
            "S3StorageErrorReason", "TenantErrorReason",
        },
        "reason:?": {
            "AppConfigDocumentErrorReason", "ConfigReason", "ConnectionLimitErrorReason",
            "GrpcTransportTimeoutsErrorReason", "HttpIpv6SourcePrefixErrorReason",
            "HttpRateLimitTierPolicyErrorReason", "HttpTransportTimeoutErrorReason",
            "RateLimitInspectionErrorReason", "RateLimitReadErrorReason", "WebSocketHandlerTimeoutErrorReason",
        },
        "field:?": {"ConfigField", "AppConfigDocumentField"},
        "min": {"u32"}, "max": {"u32"}, "min_ms": {"u64"}, "max_ms": {"u64"},
        "0:?": {"McpPolicyErrorReason", "McpLimitErrorReason"},
    }
    for slot in re.findall(r"\{([^{}]+)\}", text):
        ty = fields.get(slot.split(":")[0])
        if ty not in permitted.get(slot, set()):
            raise ValueError("unapproved diagnostic field")
    if not re.fullmatch(r"[a-zA-Z0-9_ .:;/,()'-]+", re.sub(r"\{[^{}]+\}", "field", text)):
        raise ValueError("invalid diagnostic text")
    return text


def attributes(item):
    meta = item.get("metadata", {})
    lines = []
    for doc in meta.get("docs", []):
        if not doc.isprintable() or doc.startswith("/"):
            raise ValueError("invalid API documentation")
        lines.append(("/// " + doc).rstrip())
    if "jsName" in meta:
        lines.append(f'#[wasm_bindgen(js_name = {identifier(meta["jsName"])})]')
    derives = meta.get("derives", [])
    if derives:
        if not set(derives) <= DERIVES or len(derives) != len(set(derives)):
            raise ValueError("unknown native derive")
        lines.append("#[derive(" + ", ".join(derives) + ")]")
    if "error" in meta:
        lines.append('#[error("' + error_text(item, meta["error"]) + '")]')
    if "mustUseReason" in meta:
        reason = meta["mustUseReason"]
        if meta.get("mustUse") or not re.fullmatch(r"[A-Za-z][A-Za-z0-9 .,()-]{0,159}", reason):
            raise ValueError("invalid must-use reason")
        lines.append(f'#[must_use = "{reason}"]')
    for key, flag in (("nonExhaustive", "non_exhaustive"), ("mustUse", "must_use"),
                      ("defaultVariant", "default"), ("validateString", 'serde(try_from = "String")')):
        if meta.get(key):
            lines.append(f"#[{flag}]")
    return "".join(line + "\n" for line in lines)


def record(item, variant=False):
    name = identifier(item["name"])
    start = attributes(item) + ("" if variant else "pub struct ") + name + optional(item, "generics")
    fields = item.get("fields", [])
    if not fields:
        return start + ("" if variant else ";")
    named = "name" in fields[0]
    members = []
    for field in fields:
        scopes = {"exposed": "pub ", "crateVisible": "pub(crate) ", "parentVisible": "pub(super) "}
        access = [scope for key, scope in scopes.items() if field.get(key)]
        if named != ("name" in field) or len(access) > 1 or (variant and access):
            raise ValueError("invalid native member")
        visibility = access[0] if access else ""
        label = identifier(field["name"]) + ": " if named else ""
        members.append(attributes(field) + visibility + label + expression(field["rustType"]))
    body = ",\n".join(members)
    bounds = optional(item, "constraints", " where ")
    if named:
        return start + bounds + " {\n" + body + "\n}"
    return start + "(" + body + ")" + bounds + ("" if variant else ";")


def limit_initializer(item):
    # Only the matching scalar bound may initialize each validated limit.
    limits = {
        "DEFAULT_HTTP_IN_FLIGHT_REQUEST_LIMIT": "RuntimeConcurrencyLimit",
        "DEFAULT_GRPC_IN_FLIGHT_REQUEST_LIMIT": "RuntimeConcurrencyLimit",
        "DEFAULT_WEBSOCKET_CONNECTION_LIMIT": "RuntimeConcurrencyLimit",
        "MAX_IN_FLIGHT_REQUEST_LIMIT": "RuntimeConcurrencyLimit",
        "DEFAULT_HTTP_HEADER_COUNT_LIMIT": "HttpHeaderCountLimit",
        "DEFAULT_HTTP_HEADER_BYTES_LIMIT": "HttpHeaderBytesLimit",
        "DEFAULT_BACKGROUND_TASK_CAPACITY": "TaskSetCapacity",
        "MAX_BACKGROUND_TASK_CAPACITY": "TaskSetCapacity",
    }
    ty = limits.get(item["name"])
    source = identifier(item["limitSource"])
    if not ty or ty != item["rustType"] or source != item["name"] + "_VALUE":
        raise ValueError("invalid native limit")
    constructor = "RuntimeConcurrencyLimit::new_unchecked" if ty == "RuntimeConcurrencyLimit" else ty
    maximum = {
        "RuntimeConcurrencyLimit": "MAX_IN_FLIGHT_REQUEST_LIMIT_VALUE",
        "HttpHeaderCountLimit": "MAX_HTTP_HEADER_COUNT_LIMIT_VALUE",
        "HttpHeaderBytesLimit": "MAX_HTTP_HEADER_BYTES_LIMIT_VALUE",
        "TaskSetCapacity": "MAX_BACKGROUND_TASK_CAPACITY_VALUE",
    }[ty]
    # A const initializer rejects invalid defaults at build time, even when
    # the backing scalar is private to the consuming module.
    condition = f"{source} > 0"
    if source != maximum:
        condition += f" && {source} <= {maximum}"
    return f"{{ assert!({condition}); {constructor}({source}) }}"


def constant(item):
    ty = item["rustType"]
    if "durationSeconds" in item:
        seconds = item["durationSeconds"]
        if ty != "Duration" or not re.fullmatch(r"[1-9][0-9]{0,19}", str(seconds)) or int(seconds) >= 2**64:
            raise ValueError("invalid duration")
        value = f"Duration::from_secs({seconds})"
    elif "headerName" in item:
        header = item["headerName"]
        if ty != "HeaderName" or not re.fullmatch(r"[a-z][a-z0-9-]{0,126}", header):
            raise ValueError("invalid HTTP header name")
        value = f'HeaderName::from_static("{header}")'
    elif "flag" in item:
        if ty != "bool" or not isinstance(item["flag"], bool):
            raise ValueError("invalid boolean constant")
        value = "true" if item["flag"] else "false"
    elif "limitSource" in item:
        value = limit_initializer(item)
    elif "number" in item:
        value = str(int(item["number"]))
    elif "newtypeValue" in item:
        value = f'Self({int(item["newtypeValue"])})'
    elif "text" in item:
        # Rust string escapes differ from JSON for control characters and Unicode.
        text = item["text"]
        if not text.isprintable():
            raise ValueError("non-printable native string constant")
        value = '"' + text.replace('\\', '\\\\').replace('"', '\\"') + '"'
    else:
        value = "::".join(identifier(part) for part in item["reference"].split("::"))
    return attributes(item) + f'pub const {identifier(item["name"])}: {expression(item["rustType"])} = {value};'
