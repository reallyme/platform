#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Check local dependency boundaries, compatibility ranges and cryptographic features."""

from pathlib import Path
import re
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[2]
FLOORS = {
    "reallyme-codec": (0, 4, 7),
    "reallyme-crypto": (0, 5, 3),
    "reallyme-cose": (0, 5, 2),
    "reallyme-jose": (0, 8, 2),
}
CRYPTO_FEATURES = {"hmac", "sha2"}
ADAPTER_CRYPTO_FEATURES = CRYPTO_FEATURES | {"native", "wasm"}
TRANSPORT_FIXTURE = "platform-transport-conformance"
TRANSPORT_PATH = "conformance/contracts/transport"


def check_local_dependencies(member: str, kind: str, dependencies: dict) -> list[str]:
    # cargo-deny groups private path and Git dependencies together. Keep
    # the exception narrower than that switch, including target-specific
    # declarations and dependencies inherited from the workspace.
    for name, dependency in dependencies.items():
        if not isinstance(dependency, dict):
            continue
        if dependency.get("package", name) == TRANSPORT_FIXTURE:
            if (member == "kits/server" and kind == "dev-dependencies"
                    and name == TRANSPORT_FIXTURE
                    and dependency == {"path": "../../" + TRANSPORT_PATH}):
                continue
            return ["transport conformance must remain a local Server Kit dev-dependency"]
        if "path" in dependency or "git" in dependency:
            version = dependency.get("version")
            if not isinstance(version, str) or version.strip().lower() in ("", "*", "x"):
                return ["local and Git dependencies require explicit version constraints"]
    return []


def check_crypto_identity(name: str, dependency: object) -> bool:
    package = dependency.get("package", name) if isinstance(dependency, dict) else name
    return isinstance(package, str) and (
        package.startswith("reallyme-crypto-")
        or (package == "reallyme-crypto" and name != package)
    )


def check_member_crypto(dependencies: dict) -> list[str]:
    failures = []
    for name, dependency in dependencies.items():
        if check_crypto_identity(name, dependency):
            failures.append("member cryptographic dependencies must use the named umbrella package")
            continue
        package = dependency.get("package", name) if isinstance(dependency, dict) else name
        if name != "reallyme-crypto" and package != "reallyme-crypto":
            continue
        if (name != "reallyme-crypto" or not isinstance(dependency, dict)
                or dependency.get("workspace") is not True
                or any(key in dependency for key in
                       ("package", "version", "git", "path", "registry", "registry-index"))
                or dependency.get("default-features") is True):
            failures.append("member Crypto dependencies must inherit the official workspace package")
            continue
        features = dependency.get("features", [])
        if (not isinstance(features, list) or not all(isinstance(value, str) for value in features)
                or not set(features) <= ADAPTER_CRYPTO_FEATURES):
            failures.append("member Crypto features must remain limited to HMAC/SHA-2 and backends")
    return failures


def check_dependencies(dependencies: dict) -> list[str]:
    failures = []
    if not isinstance(dependencies, dict):
        return ["workspace dependencies must be a table"]
    if any(check_crypto_identity(name, dependency) for name, dependency in dependencies.items()):
        failures.append("workspace cryptographic dependencies must use the named umbrella package")
    for name, floor in FLOORS.items():
        dependency = dependencies.get(name)
        # Framework consumers choose their protocol libraries; unused libraries
        # are not introduced just to establish a version requirement.
        if dependency is None and name != "reallyme-crypto":
            continue
        if not isinstance(dependency, dict):
            failures.append(f"{name} must use a workspace dependency table")
            continue
        requirement = dependency.get("version", "")
        match = (re.fullmatch(r"\^?(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)", requirement)
                 if isinstance(requirement, str) else None)
        version = tuple(map(int, match.groups())) if match else None
        # For these pre-1.0 crates, a caret permits patches within one minor
        # series. Reject exact pins and ranges that admit a different minor series.
        if version is None or version[:2] != floor[:2] or version < floor:
            minimum = ".".join(map(str, floor))
            failures.append(f"{name} must use a compatible caret range starting at {minimum} or later")
        if dependency.get("default-features") is not False:
            failures.append(f"{name} must disable default features")
        if any(key in dependency for key in ("path", "git", "registry", "registry-index")):
            failures.append(f"{name} must resolve from crates.io")
        if dependency.get("package", name) != name:
            failures.append(f"{name} must retain its official package identity")
        if name == "reallyme-crypto":
            features = dependency.get("features", [])
            if (not isinstance(features, list) or not all(isinstance(value, str) for value in features)
                    or set(features) != CRYPTO_FEATURES):
                failures.append("reallyme-crypto must retain the required platform feature set")
    return failures


def check_lockfile(packages: list[dict]) -> list[str]:
    failures = []
    if not isinstance(packages, list):
        return ["lockfile packages must be a list"]
    for package in packages:
        if (not isinstance(package, dict) or not isinstance(package.get("name"), str)
                or not isinstance(package.get("version"), str)):
            failures.append("lockfile package metadata is invalid")
            continue
        name = package["name"]
        for library, floor in FLOORS.items():
            if name != library and not name.startswith(library + "-"):
                continue
            version = package.get("version", "")
            match = re.fullmatch(
                r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?", version
            )
            resolved = tuple(map(int, match.groups())) if match else None
            if resolved is None or resolved[:2] != floor[:2] or resolved < floor:
                failures.append(f"{library} has a lockfile entry outside its approved compatibility range")
    return failures


def main() -> int:
    try:
        manifest = tomllib.loads((ROOT / "Cargo.toml").read_text())
        dependencies = manifest["workspace"]["dependencies"]
        packages = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
    except (OSError, KeyError, TypeError, tomllib.TOMLDecodeError):
        print("workspace dependency policy could not read the manifest", file=sys.stderr)
        return 1
    failures = check_dependencies(dependencies) + check_lockfile(packages)
    failures.extend(check_local_dependencies("workspace", "dependencies", dependencies))
    try:
        for member in manifest["workspace"]["members"]:
            member_manifest = tomllib.loads((ROOT / member / "Cargo.toml").read_text())
            if member == TRANSPORT_PATH and member_manifest["package"].get("publish") is not False:
                failures.append("transport conformance must remain unpublished")
            tables = [member_manifest, *member_manifest.get("target", {}).values()]
            for table in tables:
                for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
                    declared = table.get(kind, {})
                    failures.extend(check_local_dependencies(member, kind, declared))
                    failures.extend(check_member_crypto(declared))
    except (OSError, TypeError, KeyError, AttributeError, tomllib.TOMLDecodeError):
        failures.append("workspace dependency policy could not read a member manifest")
    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
