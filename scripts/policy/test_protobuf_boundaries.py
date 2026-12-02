# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    "protobuf_boundaries", Path(__file__).with_name("verify-protobuf-boundaries.py")
)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class ProtobufBoundaryTests(unittest.TestCase):
    def test_json_macros_cannot_bypass_schema_owned_types(self):
        for macro in ["json", "serde_json::json"]:
            source = f'let response = {macro}!({{"status": "invented"}});'
            self.assertTrue(MODULE.audit_source("apps/records/src/http.rs", source, set()))

    def test_rust_only_application_serialization_is_rejected(self):
        for trait in ["Serialize", "Deserialize", "serde::Serialize"]:
            source = f"#[derive({trait})]\npub struct Record {{ value: u32 }}"
            self.assertTrue(MODULE.audit_source("apps/records/src/record.rs", source, {"Record"}))

    def test_bidirectional_generated_mapping_is_required(self):
        source = ('#[derive(Serialize, Deserialize)]\n'
                  '#[serde(into = "crate::app_contract::AppMetadata", '
                  'try_from = "crate::app_contract::AppMetadata")]\n'
                  'pub struct AppMetadata { name: AppName }')
        self.assertFalse(MODULE.audit_source("kits/app/src/metadata/app_metadata.rs", source,
                                             {"AppMetadata"}))
        self.assertTrue(MODULE.audit_source("kits/app/src/metadata/app_metadata.rs", source, set()))
        self.assertTrue(MODULE.audit_source("kits/app/src/metadata/app_metadata.rs",
                                            source.replace("try_from", "from"), {"AppMetadata"}))

    def test_app_owned_generated_adapters_can_use_distinct_domain_names(self):
        target = "reallyme_example_contract::generated::proto::reallyme::example::v1::HelloResponse"
        source = (f'#[derive(Serialize, Deserialize)]\n'
                  f'#[serde(into = "{target}", try_from = "{target}")]\n'
                  'pub struct Greeting { text: String }')
        self.assertFalse(MODULE.audit_source("apps/example/src/greeting.rs", source,
                                             {"HelloResponse"}))

    def test_configuration_exception_does_not_allow_new_types_in_the_same_file(self):
        source = '#[derive(Deserialize)]\nstruct RawExampleServerConfig {}'
        self.assertFalse(MODULE.audit_source("servers/example/src/config.rs", source, set()))
        self.assertTrue(MODULE.audit_source("servers/example/src/config.rs",
                                            source.replace("RawExampleServerConfig", "AppRecord"), set()))

    def test_new_upstream_directory_types_require_review(self):
        source = '#[derive(Serialize)]\nstruct NewRecord {}'
        self.assertTrue(MODULE.audit_source("kits/typesense/src/typesense/client.rs", source, set()))

    def test_conditional_derive_and_aliases_require_explicit_review(self):
        for source in [
            '#[cfg_attr(feature = "json", derive(serde::Serialize))] struct NewRecord {}',
            'use serde::Serialize as Encode; #[derive(Encode)] struct NewRecord {}',
        ]:
            self.assertTrue(MODULE.audit_source("apps/records/src/record.rs", source, set()))

    def test_application_error_code_cannot_be_defined_only_in_rust(self):
        source = 'let code = AppErrorCode::new("invented_reason");'
        self.assertTrue(MODULE.audit_source("apps/records/src/error.rs", source, set()))

    def test_custom_deserializer_requires_review(self):
        source = "impl<'de> Deserialize<'de> for NewRecord {}"
        self.assertTrue(MODULE.audit_source("apps/records/src/record.rs", source, set()))

    def test_custom_serializer_cannot_bypass_the_schema_mapping(self):
        source = 'impl Serialize for NewRecord {}'
        self.assertTrue(MODULE.audit_source("apps/records/src/record.rs", source, set()))


if __name__ == "__main__":
    unittest.main()
