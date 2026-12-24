# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

from io import BytesIO
import unittest
from unittest.mock import patch

from buf_descriptors import read_descriptor_set


class DescriptorTests(unittest.TestCase):
    def test_exact_budget(self):
        data = b'{"file":[{"name":"service/v1/rpc.proto"}]}'
        with patch("buf_descriptors.MAX_DESCRIPTOR_BYTES", len(data)):
            self.assertEqual(read_descriptor_set(BytesIO(data))["file"][0]["name"], "service/v1/rpc.proto")
            with self.assertRaises(ValueError):
                read_descriptor_set(BytesIO(data + b" "))

    def test_ambiguous_or_malformed_descriptors(self):
        for data in [
            b'{}', b'[]', b'{"file":[]}', b'{"file":[1]}', b'{"file":null}',
            b'{"file":[{"name":"../rpc.proto"}]}',
            b'{"file":[{"name":"a.proto","name":"b.proto"}]}',
            b'{"file":[{"name":"a.proto"},{"name":"a.proto"}]}',
            b'{"file":[{"name":"a.proto","options":{"value":NaN}}]}',
            b'{"file":[{"name":"a.proto","options":{"key":1,"key":2}}]}',
            b'{"file":' + b'[' * 2048 + b']' * 2048 + b'}',
            b'\xff',
        ]:
            with self.subTest(data=data[:64]), self.assertRaises(ValueError):
                read_descriptor_set(BytesIO(data))
