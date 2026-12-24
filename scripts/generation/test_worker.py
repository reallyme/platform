# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Verify that changes to the host contract fail generation before TypeScript compilation."""

from io import BytesIO
from pathlib import Path
import runpy
import subprocess
import unittest

from buf_descriptors import read_descriptor_set

ROOT = Path(__file__).resolve().parents[2]
API = runpy.run_path(str(Path(__file__).with_name("generate-worker.py")))


class WorkerTests(unittest.TestCase):
    def setUp(self):
        descriptor = subprocess.check_output([
            "buf", "build", "--path", "proto/reallyme/platform/sdk/v1/mcp_sdk_wasm.proto",
            "--as-file-descriptor-set", "--exclude-imports", "--exclude-source-info", "-o", "-#format=json",
        ], cwd=ROOT / "apps/platform/contract")
        file, = read_descriptor_set(BytesIO(descriptor))["file"]
        self.module = file["options"]["[reallyme.platform.sdk.v1.native_module]"]
        self.spec = self.module["workerApi"]

    def test_guard_and_package_signatures(self):
        self.assertIn("bytes: Uint8Array", API["_bindings"](self.module))
        self.assertIn("fetchIntrospection?: McpOAuthTransport", API["_entrypoint"](self.spec))
        self.spec["operations"][0]["parameters"][0]["type"] = "any"
        with self.assertRaises(ValueError):
            API["_entrypoint"](self.spec)
        self.spec["operations"].pop()
        with self.assertRaises(ValueError):
            API["_entrypoint"](self.spec)

    def test_untrusted_limits_and_metadata(self):
        for key, value in (("maxStreamLimitMs", 0), ("resourceMetadataPath", "https://example.com"),
                           ("rejection", ["unexpected'"]), ("maxStreamLimitMs", 86400001)):
            with self.subTest(key=key), self.assertRaises(ValueError):
                API["_bindings"](self.module | {"workerApi": self.spec | {key: value}})
        self.spec["streamLimits"][0]["defaultMs"] = 86400001
        with self.assertRaises(ValueError):
            API["_bindings"](self.module)


if __name__ == "__main__":
    unittest.main()
