# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    "reallyme_dependencies", Path(__file__).with_name("verify-reallyme-dependencies.py")
)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class LocalDependencyTests(unittest.TestCase):
    def test_transport_fixture_cannot_be_a_dependency(self):
        fixture = "platform-transport-conformance"
        for dependency in [
            {fixture: "1.0"},
            {fixture: {"workspace": True}},
            {"renamed": {"package": fixture, "path": "../transport", "version": "^1.0"}},
        ]:
            self.assertTrue(MODULE.check_local_dependencies(dependency))

    def test_other_local_and_git_dependencies_keep_version_checks(self):
        for source in [{"path": "../other"}, {"git": "https://example.invalid/project"}]:
            for version in [{}, {"version": "*"}, {"version": "  "}, {"version": " * "},
                            {"version": "x"}, {"version": "X"}]:
                self.assertTrue(MODULE.check_local_dependencies(
                    {"other": source | version}))
            self.assertFalse(MODULE.check_local_dependencies(
                {"other": source | {"version": "^1.0"}}))


class ReallyMeDependencyTests(unittest.TestCase):
    def dependencies(self, requirement="0.6.1"):
        return {"reallyme-crypto": {
            "version": requirement, "default-features": False,
            "features": sorted(MODULE.CRYPTO_FEATURES),
        }}

    def test_compatible_patches_are_allowed_without_adding_unused_libraries(self):
        for requirement in ["0.6.1", "^0.6.1", "0.6.12", "^0.6.99"]:
            self.assertFalse(MODULE.check_dependencies(self.dependencies(requirement)))

    def test_exact_old_and_cross_series_ranges_are_rejected(self):
        for requirement in ["=0.6.1", "0.6.0", "0.7.0", "*", ">=0.6.1", "0.6", "0.5.7"]:
            self.assertTrue(MODULE.check_dependencies(self.dependencies(requirement)))

    def test_optional_library_floors_apply_when_declared(self):
        for name, valid, invalid in [
            ("reallyme-codec", "^0.5.2", "^0.5.1"),
            ("reallyme-codec-proto", "^0.5.2", "^0.5.1"),
            ("reallyme-cose", "0.6.1", "0.6.0"),
            ("reallyme-jose", "0.10.1", "0.10.0"),
        ]:
            dependencies = self.dependencies()
            dependencies[name] = {"version": valid, "default-features": False}
            self.assertFalse(MODULE.check_dependencies(dependencies))
            dependencies[name]["version"] = invalid
            self.assertTrue(MODULE.check_dependencies(dependencies))

    def test_indirect_components_cannot_regress_below_the_requested_floor(self):
        valid = [
            {"name": "reallyme-codec-pem", "version": "0.5.2+build.1"},
            {"name": "reallyme-cose-proto", "version": "0.6.1"},
            {"name": "reallyme-crypto-core", "version": "0.6.1"},
            {"name": "reallyme-jose", "version": "0.10.1"},
        ]
        self.assertFalse(MODULE.check_lockfile(valid))
        for name, version in [
            ("reallyme-codec-pem", "0.5.1"),
            ("reallyme-codec-pem", "0.6.0"),
            ("reallyme-codec-pem", "0.5.3-rc.1"),
            ("reallyme-codec-pem", "0.5.2+invalid..metadata"),
            ("reallyme-cose-proto", "0.6.0"),
            ("reallyme-crypto-core", "0.6.0"),
            ("reallyme-jose", "0.10.0"),
        ]:
            with self.subTest(name=name, version=version):
                self.assertTrue(MODULE.check_lockfile([{"name": name, "version": version}]))

    def test_malformed_policy_inputs_fail_without_parser_diagnostics(self):
        self.assertTrue(MODULE.check_dependencies(None))
        self.assertTrue(MODULE.check_lockfile(None))
        self.assertTrue(MODULE.check_lockfile([{"name": []}]))
        dependencies = self.dependencies()
        dependencies["reallyme-crypto"]["version"] = []
        self.assertTrue(MODULE.check_dependencies(dependencies))

    def test_source_and_feature_changes_require_review(self):
        for field, value in [
            ("default-features", True), ("features", ["native"]),
            ("features", ["dispatch", "hmac", "sha2"]), ("path", "../crypto"),
            ("git", "https://example.invalid/crypto"), ("package", "other-package"),
        ]:
            dependencies = self.dependencies()
            dependencies["reallyme-crypto"][field] = value
            self.assertTrue(MODULE.check_dependencies(dependencies))

    def test_members_cannot_activate_unused_algorithms_or_override_the_workspace(self):
        dependency = {"workspace": True, "features": ["native", "hmac", "sha2"]}
        self.assertFalse(MODULE.check_member_crypto({"reallyme-crypto": dependency}))
        for field, value in [
            ("features", ["slh-dsa"]), ("features", ["dispatch"]),
            ("version", "0.6.1"), ("default-features", True), ("workspace", False),
        ]:
            changed = dict(dependency, **{field: value})
            self.assertTrue(MODULE.check_member_crypto({"reallyme-crypto": changed}))
        self.assertTrue(MODULE.check_member_crypto({
            "crypto": {"package": "reallyme-crypto", "version": "0.6.1"}
        }))
        split = {"reallyme-crypto-slh-dsa": {"version": "0.6.1"}}
        self.assertTrue(MODULE.check_member_crypto(split))
        self.assertTrue(MODULE.check_dependencies(self.dependencies() | split))
        alias = {"crypto": {"package": "reallyme-crypto", "version": "0.6.1"}}
        self.assertTrue(MODULE.check_dependencies(self.dependencies() | alias))


if __name__ == "__main__":
    unittest.main()
