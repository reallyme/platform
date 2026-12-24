# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Exercise the security-sensitive parts of descriptor projection."""

from pathlib import Path
import runpy
import unittest

GENERATOR = runpy.run_path(str(Path(__file__).with_name("generate-typesense.py")))
PROJECT = GENERATOR["project_field"]


class TypesenseProjectionTests(unittest.TestCase):
    def test_errors_retain_only_presence(self):
        field = dict(name="error", type="TYPE_MESSAGE", typeName=".google.protobuf.Value",
                     label="LABEL_OPTIONAL", options=dict(debugRedact=True))
        output = PROJECT("search", "MultiSearchResult", field)
        self.assertIn("error_present: bool", output)
        self.assertNotIn("Value", output)
        for change in (dict(options={}), dict(type="TYPE_STRING"), dict(label="LABEL_REPEATED"),
                       dict(typeName=".google.protobuf.Struct"), dict(oneofIndex=0)):
            with self.assertRaises(ValueError):
                PROJECT("search", "MultiSearchResult", field | change)

    def test_import_error_is_optional_text(self):
        field = dict(name="error", type="TYPE_STRING", label="LABEL_OPTIONAL",
                     proto3Optional=True, options=dict(debugRedact=True))
        self.assertIn("Option<String>", PROJECT("import", "RawImportLine", field))
        with self.assertRaises(ValueError):
            PROJECT("import", "RawImportLine", field | dict(options={}))

    def test_invalid_page_width_is_rejected(self):
        field = dict(name="per_page", type="TYPE_UINT32", label="LABEL_OPTIONAL")
        self.assertIn("per_page: u8", PROJECT("search", "SearchRequest", field))
        with self.assertRaises(ValueError):
            PROJECT("search", "SearchRequest", field | dict(type="TYPE_UINT64"))

    def test_flattening_must_not_hide_a_duplicate_field(self):
        collection = dict(name="collection", type="TYPE_STRING", label="LABEL_OPTIONAL")
        parameters = dict(name="parameters", typeName="." + GENERATOR["PACKAGE"] + ".SearchRequest",
                          label="LABEL_OPTIONAL", options=dict(debugRedact=True))
        definitions = dict(MultiSearchRequestItem=dict(field=[collection, parameters]),
                           SearchRequest=dict(field=[collection]))
        with self.assertRaises(ValueError):
            GENERATOR["render"]("search", "MultiSearchRequestItem", definitions)


if __name__ == "__main__":
    unittest.main()
