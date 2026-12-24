# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Project persisted messages into validated tenant state and record discriminators."""

from pathlib import Path
import subprocess
import sys

from buf_descriptors import read_descriptor_set

HEADER = """// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/storage/v1/tenant.proto. Do not edit.

"""
PACKAGE = "reallyme.platform.storage.v1"
# Stable discriminators predate these projections. Never derive them from
# descriptor ordering or from the spelling of a message name.
TAGS = {
    "SchemaVersion": "S", "CreationTime": "C", "Reservation": "R", "Completion": "T",
    "ActiveOperation": "A", "GenerationCutoff": "G", "OperatorDeleteRecord": "I",
}
FIELDS = {
    "original_id": ("TYPE_INT64", "i64"),
    "generation": ("TYPE_UINT64", "ReservationGeneration"),
    "epoch": ("TYPE_UINT64", "u64"),
    "claimant": ("TYPE_BYTES", "ReservationId"),
    "expires_at": ("TYPE_INT64", "i64"),
    "phase": ("TYPE_ENUM", "Phase"),
    "outcome": ("TYPE_ENUM", "TenantDeleteResolution"),
}
VIEWS = {
    "Reservation": ("StoredReservation", ("original_id", "generation", "epoch", "claimant", "expires_at", "phase")),
    "Completion": ("CompletionTombstone", ("original_id", "generation", "outcome")),
}


def projection(message):
    name, keys = VIEWS[message["name"]]
    fields = sorted(message["field"], key=lambda field: field["number"])
    lines = ["#[derive(Clone, Copy)]", f"pub(super) struct {name} {{"]
    for number, (key, field) in enumerate(zip(keys, fields, strict=True), 1):
        kind, native = FIELDS[key]
        if (field["number"] != number or field["name"] != key or field["type"] != kind
                or field["label"] != "LABEL_OPTIONAL"
                or bool(field.get("proto3Optional")) != (key == "original_id")):
            raise ValueError("incompatible tenant reservation field")
        if key == "claimant" and not field.get("options", {}).get("debugRedact"):
            raise ValueError("unredacted tenant claimant")
        if kind == "TYPE_ENUM":
            expected = "ReservationPhase" if key == "phase" else "DeleteOutcome"
            if field["typeName"] != f".{PACKAGE}.{expected}":
                raise ValueError("incorrect tenant state enum")
        lines.append(f"pub(super) {key}: {native},")
    return "\n".join([*lines, "}"])


def bindings(messages):
    if set(messages) != set(TAGS) | {"OperatorDeleteReservation"} or len(set(TAGS.values())) != len(TAGS):
        raise ValueError("invalid persisted record inventory")
    lines = [
        "// Bind each discriminator to its message so unrelated records cannot share a tag.",
        "pub(crate) trait PersistedMessage: Message {",
        "const TAG: u8;",
        "const MAX_BYTES: usize = MAX_PERSISTED_RECORD_BYTES;",
        "}",
    ]
    for name, tag in TAGS.items():
        if name not in ("SchemaVersion", "CreationTime"):
            lines.append('#[cfg(feature = "tenant-admin")]')
        lines.extend([f"impl PersistedMessage for {name} {{", f"const TAG: u8 = b'{tag}';"])
        if name == "OperatorDeleteRecord":
            lines.append("const MAX_BYTES: usize = super::fdb::tenant::admin::delete_intent::MAX_DELETE_RECORD_BYTES;")
        lines.append("}")
    return "\n".join(lines)


def main():
    schema, = read_descriptor_set(sys.stdin.buffer)["file"]
    if schema["package"] != PACKAGE:
        raise ValueError("unexpected storage package")
    messages = {item["name"]: item for item in schema["messageType"]}
    views = [projection(messages[key]) for key in VIEWS]
    views.append("pub(super) enum ReservationRecord { Full(StoredReservation), Tombstone(CompletionTombstone), }")
    output = Path(__file__).resolve().parents[2] / "kits/foundationdb/src/generated/native"
    output.mkdir(parents=True, exist_ok=True)
    for name, source in (("persisted_record", bindings(messages)), ("reservation_record", "\n\n".join(views))):
        result = subprocess.run(["rustfmt", "--edition", "2024", "--emit", "stdout"],
                                input=HEADER + source, text=True, stdout=subprocess.PIPE, check=True)
        (output / (name + ".rs")).write_text(result.stdout, encoding="utf-8")


if __name__ == "__main__":
    main()
