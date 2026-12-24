#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Emit host-neutral Rust RPC identities from Buf's file descriptor set."""

import argparse
from pathlib import Path
import re
import sys

from buf_descriptors import read_descriptor_set

IDENTIFIER = re.compile(r"[A-Za-z_][A-Za-z0-9_]*\Z")
PACKAGE = re.compile(r"[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*\Z")


def constant_name(value: str) -> str:
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", value).upper()


def render(descriptors: object, prefix: str) -> str:
    if not isinstance(descriptors, dict) or not IDENTIFIER.fullmatch(prefix):
        raise ValueError("invalid descriptor set or constant prefix")
    files = descriptors.get("file")
    if not isinstance(files, list) or not files:
        raise ValueError("descriptor set must contain files")
    if any(not isinstance(file, dict) or not isinstance(file.get("package"), str) for file in files):
        raise ValueError("invalid file descriptor")
    packages = {file["package"] for file in files}
    if len(packages) != 1:
        raise ValueError("RPC metadata requires one protobuf package")
    package = next(iter(packages))
    if not isinstance(package, str) or not PACKAGE.fullmatch(package):
        raise ValueError("invalid protobuf package")
    bindings = []
    values = {f"{prefix}_PROTO_PACKAGE": package}
    for file in files:
        services = file.get("service", [])
        if not isinstance(services, list):
            raise ValueError("invalid service descriptor list")
        for service in services:
            if not isinstance(service, dict):
                raise ValueError("invalid service descriptor")
            name = service.get("name")
            methods = service.get("method", [])
            if not isinstance(name, str) or not IDENTIFIER.fullmatch(name):
                raise ValueError("invalid protobuf service name")
            if not isinstance(methods, list):
                raise ValueError("invalid method descriptor list")
            service_prefix = constant_name(name.removesuffix("Service"))
            service_key = f"{service_prefix}_RPC_SERVICE_NAME"
            if service_key in values:
                raise ValueError("colliding RPC constant names")
            values[service_key] = f"{package}.{name}"
            for method in methods:
                method_name = method.get("name") if isinstance(method, dict) else None
                if not isinstance(method_name, str) or not IDENTIFIER.fullmatch(method_name):
                    raise ValueError("invalid protobuf method name")
                method_prefix = f"{service_prefix}_{constant_name(method_name)}_RPC"
                if f"{method_prefix}_PATH" in values:
                    raise ValueError("colliding RPC method constant names")
                if prefix == "EXAMPLE":
                    bindings.append(f"""
/// Backward-compatible Connect alias for the canonical RPC path.
pub const {service_prefix}_{constant_name(method_name)}_CONNECT_RPC_PATH: &str = {method_prefix}_PATH;

/// Canonical protobuf RPC method metadata.
pub const {method_prefix}: ExampleRpcMethodPath = ExampleRpcMethodPath::new(
    {service_key},
    {method_prefix}_METHOD_NAME,
    {method_prefix}_PATH,
);
""")
                values[f"{method_prefix}_METHOD_NAME"] = method_name
                values[f"{method_prefix}_PATH"] = f"/{package}.{name}/{method_name}"
    header = (
        "// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited\n"
        "// SPDX-License-Identifier: MIT OR Apache-2.0\n\n"
        "// @generated from protobuf descriptors. DO NOT EDIT.\n\n"
    )
    identities = header + "\n".join(
        # Package, service and method names have already passed the ASCII identifier grammar.
        f'/// Protobuf-derived RPC identity.\npub const {name}: &str = "{value}";'
        for name, value in values.items()
    ) + "\n"

    if not bindings:
        return identities
    return identities + """
/// Canonical RPC method path metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExampleRpcMethodPath {
    service_name: &'static str,
    method_name: &'static str,
    path: &'static str,
}

impl ExampleRpcMethodPath {
    /// Constructs static RPC path metadata.
    pub const fn new(
        service_name: &'static str,
        method_name: &'static str,
        path: &'static str,
    ) -> Self {
        Self {
            service_name,
            method_name,
            path,
        }
    }

    /// Returns the fully qualified protobuf service name.
    pub const fn service_name(self) -> &'static str {
        self.service_name
    }

    /// Returns the protobuf method name.
    pub const fn method_name(self) -> &'static str {
        self.method_name
    }

    /// Returns the canonical Connect/gRPC method path.
    pub const fn path(self) -> &'static str {
        self.path
    }
}
""" + "".join(bindings)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--package-prefix", required=True)
    args = parser.parse_args()
    try:
        output = render(read_descriptor_set(sys.stdin.buffer), args.package_prefix)
        args.output.write_text(output)
    except (ValueError, OSError):
        print("RPC metadata generation failed: invalid descriptors or output", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
