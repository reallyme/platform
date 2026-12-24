#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Reject Rust-owned serialized application contracts outside schema adapters."""

from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]

# The JSONC duplicate-key visitor is input validation, independent of schema shape.
SERIALIZERS = {"kits/app/src/config/jsonc/unique_keys.rs": {"UniqueJson"}}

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
