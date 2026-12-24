# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    "rpc_metadata", Path(__file__).with_name("generate-rpc-metadata.py")
)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class RpcMetadataTests(unittest.TestCase):
    def descriptors(self, package="example.v1", method="Read"):
        return {"file": [{"package": package, "service": [
            {"name": "RecordsService", "method": [{"name": method}]}
        ]}]}

    def test_schema_package_and_method_changes_reach_every_identity(self):
        original = MODULE.render(self.descriptors(), "EXAMPLE")
        changed = MODULE.render(self.descriptors("renamed.v2", "Write"), "EXAMPLE")
        self.assertIn('RECORDS_READ_RPC_PATH: &str = "/example.v1.RecordsService/Read"', original)
        self.assertIn('RECORDS_WRITE_RPC_METHOD_NAME: &str = "Write"', changed)
        self.assertIn('RECORDS_WRITE_RPC_PATH: &str = "/renamed.v2.RecordsService/Write"', changed)
        self.assertIn("RECORDS_WRITE_CONNECT_RPC_PATH: &str = RECORDS_WRITE_RPC_PATH", changed)
        self.assertIn("RECORDS_WRITE_RPC: ExampleRpcMethodPath", changed)
        self.assertNotIn("ExampleRpcMethodPath", MODULE.render(self.descriptors(), "CONFORMANCE"))
        self.assertNotIn("example.v1", changed)
        self.assertNotIn("RECORDS_READ", changed)

    def test_invalid_descriptors_and_identifier_collisions_are_rejected(self):
        invalid = [None, {}, {"file": []}, {"file": [None]}, {"file": [{"package": []}]},
                   self.descriptors('bad"package'), self.descriptors(method='bad/method')]
        mixed = self.descriptors()
        mixed["file"].append({"package": "other.v1"})
        invalid.append(mixed)
        duplicate = self.descriptors()
        duplicate["file"][0]["service"][0]["method"].append({"name": "Read"})
        invalid.append(duplicate)
        for descriptors in invalid:
            with self.subTest(descriptors=descriptors), self.assertRaises(ValueError):
                MODULE.render(descriptors, "EXAMPLE")

    def test_message_only_schema_files_share_the_same_package(self):
        descriptors = self.descriptors()
        descriptors["file"].append({"package": "example.v1", "messageType": [{"name": "Failure"}]})
        self.assertEqual(MODULE.render(descriptors, "EXAMPLE"),
                         MODULE.render(self.descriptors(), "EXAMPLE"))


if __name__ == "__main__":
    unittest.main()
