# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Exercise the same descriptors that produce the native API in CI."""

import importlib.util
from io import BytesIO
from pathlib import Path
import re
import subprocess
import unittest

from buf_descriptors import read_descriptor_set

ROOT = Path(__file__).resolve().parents[2]


def load_generator(name):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def records(package):
    descriptor = subprocess.check_output([
        "buf", "build", "--path", f"proto/reallyme/platform/{package}/v1",
        "--as-file-descriptor-set", "--exclude-imports", "--exclude-source-info",
        "-o", "-#format=json",
    ], cwd=ROOT / "apps/platform/contract")
    schema, = read_descriptor_set(BytesIO(descriptor))["file"]
    return {item["name"]: item for item in schema["messageType"] + schema["enumType"]}


class ProjectionTests(unittest.TestCase):
    def test_every_specialized_projection_has_a_consumer(self):
        # A removed projection must fail CI even when regeneration leaves an
        # older file untouched. Inspect references without deleting local work.
        for crate in ("workers/example", "kits/mcp", "kits/hsm", "kits/hsm/connect", "kits/postgres",
                      "kits/nats", "kits/valkey", "kits/app", "kits/server", "kits/s3", "kits/foundationdb",
                      "apps/example/contract", "servers/example", "kits/typesense"):
            source = ROOT / crate / "src"
            generated = source / "generated"
            folders = [generated] if crate == "kits/typesense" else [
                generated / "native", generated / "documents"
            ]
            expected = {path.resolve() for folder in folders for path in folder.rglob("*.rs")}
            included = set()
            for path in source.rglob("*.rs"):
                if generated in path.parents:
                    continue
                for target in re.findall(r'include!\("([^"]+)"\)', path.read_text(encoding="utf-8")):
                    item = (path.parent / target).resolve()
                    if any(folder in item.parents for folder in folders):
                        included.add(item)
            self.assertTrue(expected, crate)
            self.assertEqual(expected, included, crate)

    def test_app_strings_reject_incompatible_wire_fields(self):
        api = load_generator("generate-native")
        types = {(api.APP_SCHEMA, name): item for name, item in records("app").items()}
        for part in ("native", "documents"):
            types.update({(f"reallyme.platform.{part}.v1", name): item for name, item in records(part).items()})
        for view, fields in api.APP_STRINGS.items():
            self.assertIn("Self::new(value)", api.render_app_string(view, fields, types))
            for message, name, _ in fields:
                record = next(item for (_, key), item in types.items() if key == message)
                field = next(item for item in record["field"] if item["name"] == name)
                for change in ({"number": 99}, {"type": "TYPE_BYTES"}, {"label": "LABEL_REPEATED"},
                               {"oneofIndex": 0}, {"proto3Optional": True}, {"options": {"debugRedact": True}}):
                    original = field.copy()
                    field.update(change)
                    with self.assertRaises(ValueError):
                        api.render_app_string(view, fields, types)
                    field.clear()
                    field.update(original)

    def test_app_views_reject_ambiguous_mapping(self):
        api = load_generator("generate-native")
        source = records("app")["AppConfigSource"]
        self.assertNotIn("Debug", api.render_app(api.APP_SCHEMA, source))
        source["field"][1]["name"] = "unclassified"
        with self.assertRaises(ValueError):
            api.render_app(api.APP_SCHEMA, source)
        policy = records("native")["ConnectFrameworkPolicy"]
        self.assertIn("#[default]", api.render_app(api.NATIVE, policy))
        policy["value"].append({"name": "CONNECT_FRAMEWORK_POLICY_OTHER", "number": 2})
        with self.assertRaises(ValueError):
            api.render_app(api.NATIVE, policy)

    def test_http_views_preserve_null_and_restrict_worker_status(self):
        api = load_generator("generate-native")
        http = records("http")
        _, status = api.http_views.enum_view(http["HealthStatus"], api.rust_docs)
        self.assertNotIn("HealthStatus::Ok", status)
        self.assertIn("HealthStatus::Serving", status)
        version = http["VersionResponse"]
        self.assertIn("map_or_else(Value::null", api.render(api.HTTP, version)[2])
        version["field"][2]["typeName"] = ".unrecognized.Value"
        with self.assertRaises(ValueError):
            api.http_views.message_codec("VersionResponse", version)
        docs = load_generator("generate-documents")
        cookies = records("documents")["RawCookieConfig"]
        self.assertIn("Option<AppCookieDomain>", docs.validated_view(cookies)[1])
        cookies["field"].pop()
        with self.assertRaises(ValueError):
            docs.validated_view(cookies)

    def test_storage_projections_preserve_presence_and_redaction(self):
        storage = load_generator("generate-storage")
        schema = records("storage")
        reservation = schema["Reservation"]
        self.assertIn("claimant: ReservationId", storage.projection(reservation))
        self.assertIn("outcome: TenantDeleteResolution", storage.projection(schema["Completion"]))
        for index, change in [(0, {"proto3Optional": False}), (1, {"type": "TYPE_STRING"}),
                              (3, {"options": {}}), (5, {"typeName": ".unknown.Phase"})]:
            fields = reservation["field"].copy()
            fields[index] = fields[index] | change
            with self.assertRaises(ValueError):
                storage.projection(reservation | {"field": fields})
        with self.assertRaises(ValueError):
            storage.bindings({})

    def test_validated_server_document_shapes(self):
        docs = load_generator("generate-documents")
        schema = records("documents")
        for name, bounded in [("RawConnectionLimits", "RuntimeConcurrencyLimit"),
                              ("RawExternalOriginPolicy", "TrustedProxyHeaderFamily"),
                              ("TailscaleServiceResolverConfigDocument", "AppServiceEndpointScheme")]:
            message = schema[name]
            self.assertIn(bounded, docs.validated_view(message)[1])
            message["field"].pop()
            with self.assertRaises(ValueError):
                docs.validated_view(message)

    def test_credentials_are_never_plain_strings(self):
        generator = load_generator("generate-native")
        types = records("native")
        for name, member in (("PostgresConfigInput", "connection_uri"), ("ValkeyConfigInput", "password")):
            item = types[name]
            self.assertIn("SecretString", generator.render(generator.NATIVE, item)[2])
            field = next(f for f in item["field"] if f["name"] == member)
            field["options"]["debugRedact"] = False
            with self.assertRaises(ValueError):
                generator.render(generator.NATIVE, item)

    def test_connector_choices_preserve_redaction_and_wire_identity(self):
        api = load_generator("generate-native")
        types = records("native")
        for name in api.POLICY_CHOICES:
            policy = types[name]
            api.validate_policy(policy)
            policy["field"][0]["number"] = 99
            with self.assertRaises(ValueError):
                api.validate_policy(policy)
        trust = records("native")["PostgresTrustRoots"]
        trust["field"][1]["options"]["debugRedact"] = False
        with self.assertRaises(ValueError):
            api.validate_policy(trust)

    def test_borrowed_and_wiping_fields(self):
        api = load_generator("generate-native")
        types = records("native")
        def view(name):
            return api.render(api.NATIVE, types[name])[2]

        self.assertIn("body: &'a [u8]", view("BoundedHttpsRequest"))
        self.assertIn("ZeroizeOnDrop", view("BoundedHttpsResponse"))
        self.assertIn("ZeroizeOnDrop", view("S3PutObjectRequest"))
        self.assertIn("Option<&'a secrecy::SecretString>", view("S3SignedRequest"))
        self.assertIn("authorization: Zeroizing<String>", view("S3SignedRequest"))
        self.assertNotIn("Debug", view("S3SignedRequest"))
        body = next(f for f in types["BoundedHttpsRequest"]["field"] if f["name"] == "body")
        body["label"] = "LABEL_REPEATED"
        with self.assertRaises(ValueError):
            view("BoundedHttpsRequest")

    def test_unknown_enum_and_missing_uuid_redaction_are_rejected(self):
        docs = load_generator("generate-documents")
        types = records("documents")
        trace = types["TraceId"]
        self.assertIn("#[serde(transparent)]", docs.render(trace)[1])
        trace["field"][0]["options"]["debugRedact"] = False
        with self.assertRaises(ValueError):
            docs.render(trace)
        profile = types["AppConfigProfile"]
        profile["value"][0]["name"] = "APP_CONFIG_PROFILE_DEFAULT"
        with self.assertRaises(ValueError):
            docs.render(profile)

    def test_validated_config_accessors_borrow_without_exposing_construction(self):
        docs = load_generator("generate-documents")
        document = records("documents")["RawAppJsoncConfigDocument"]
        _, view = docs.validated_view(document)
        self.assertIn(
            "pub const fn public_base_url(&self) -> Option<&AppBaseUrl> { self.public_base_url.as_ref() }", view
        )
        self.assertIn("pub const fn cookies(&self) -> Option<&AppCookieConfig> { self.cookies.as_ref() }", view)
        self.assertIn("pub const fn custom(&self) -> &TCustom { &self.custom }", view)
        self.assertIn("pub const fn reflection_enabled(&self) -> bool { self.reflection_enabled }", view)
        self.assertNotIn("fn new(", view)
        for index, field in enumerate(document["field"]):
            fields = document["field"].copy()
            fields[index] = field | dict(proto3Optional=not field.get("proto3Optional", False))
            with self.subTest(name=field["name"]), self.assertRaises(ValueError):
                docs.validated_view(document | dict(field=fields))

    def test_jsonc_projection_rejects_unapproved_map_types(self):
        docs = load_generator("generate-documents")
        document = records("documents")["RawAppJsoncConfigDocument"]
        view = docs.render(document)[1]
        self.assertIn("#[serde(flatten)]", view)
        self.assertIn("#[serde(deny_unknown_fields)]", view)
        self.assertIn("BTreeMap<String, RawDownstreamEndpointConfig>", view)
        document["nestedType"][0]["field"][1]["typeName"] = ".google.protobuf.Value"
        with self.assertRaises(ValueError):
            docs.render(document)


if __name__ == "__main__":
    unittest.main()
