# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Read Buf FileDescriptorSet output before projecting any source files."""

import json
from typing import BinaryIO, NoReturn

# Bound the compiler handoff even when a descriptor includes source comments.
MAX_DESCRIPTOR_BYTES = 16 * 1024 * 1024


def _unique_members(pairs: list[tuple[str, object]]) -> dict[str, object]:
    members = {}
    for key, value in pairs:
        if key in members:
            raise ValueError("duplicate protobuf descriptor member")
        members[key] = value
    return members


def _reject_constant(_value: str) -> NoReturn:
    raise ValueError("non-finite descriptor number")


def read_descriptor_set(stream: BinaryIO) -> dict:
    raw = stream.read(MAX_DESCRIPTOR_BYTES + 1)
    if len(raw) > MAX_DESCRIPTOR_BYTES:
        raise ValueError("protobuf descriptor set exceeds the input limit")
    try:
        descriptor = json.loads(raw.decode("utf-8"), object_pairs_hook=_unique_members,
                                parse_constant=_reject_constant)
    except (RecursionError, UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ValueError("malformed protobuf descriptor set") from error
    if not isinstance(descriptor, dict) or set(descriptor) != {"file"}:
        raise ValueError("expected a protobuf file descriptor set")
    files = descriptor["file"]
    if not isinstance(files, list) or not files:
        raise ValueError("expected at least one protobuf file descriptor")
    names = set()
    for item in files:
        name = item.get("name") if isinstance(item, dict) else None
        if (not isinstance(name, str) or not name.endswith(".proto") or not name.isprintable()
                or "\\" in name or any(part in ("", ".", "..") for part in name.split("/"))):
            raise ValueError("invalid protobuf descriptor path")
        if name in names:
            raise ValueError("duplicate protobuf file descriptor")
        names.add(name)
    return descriptor
