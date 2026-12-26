# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Keep native options declarative and reject incompatible bindings."""

from pathlib import Path
import runpy
import subprocess
import tempfile
import unittest

from sdk_declarations import error_text

API = runpy.run_path(str(Path(__file__).with_name("generate-sdk.py")))


class NativeInterfaceTests(unittest.TestCase):
    def test_enum_label_projection_preserves_tokens_and_optional_reverse_lookup(self):
        entries = [dict(variant="Get", token="GET"), dict(variant="Other", token="other-value")]
        method = dict(name="as_str", receiver="self", result="&'static str", constant=True,
                      metadata=dict(mustUse=True), labels=dict(entries=entries))
        module = dict(implementations=[dict(owner="Method", operations=[method])])
        code = API["render"](module)
        self.assertIn("#[must_use]\npub const fn as_str(self) -> &'static str", code)
        self.assertIn('Self::Get => "GET"', code)
        self.assertIn('Self::Other => "other-value"', code)
        self.assertNotIn("from_label", code)
        method["labels"]["reverse"] = True
        code = API["render"](module)
        self.assertIn('"GET" => Some(Self::Get)', code)
        self.assertIn('"other-value" => Some(Self::Other)', code)
        self.assertIn("_ => None", code)

    def test_enum_labels_reject_ambiguous_tokens_and_invalid_accessors(self):
        entry = dict(variant="Fast", token="fast")
        method = dict(name="as_str", receiver="self", result="&'static str", labels=dict(entries=[entry]))
        for entries in [[], [entry, dict(variant="Slow", token="fast")],
                        [entry, dict(variant="Fast", token="FAST")], [entry | dict(variant="Self::Fast")],
                        [{}]]:
            with self.subTest(entries=entries), self.assertRaises(ValueError):
                API["label_methods"](method | dict(labels=dict(entries=entries)))
        for token in ["", 'x" => unreachable!()', "x\ny", "x" * 129]:
            with self.subTest(token=token), self.assertRaises(ValueError):
                API["label_methods"](method | dict(labels=dict(entries=[entry | dict(token=token)])))
        for change in [dict(receiver="&self"), dict(name="parse"), dict(result="String"),
                       dict(asynchronous=True), dict(metadata=dict(jsName="get")), dict(copyField="token")]:
            with self.subTest(change=change), self.assertRaises(ValueError):
                API["label_methods"](method | change)

    def test_plain_constructors_move_only_the_owning_fields(self):
        fields = [dict(name="core", rustType="TCore"), dict(name="ports", rustType="TPorts")]
        item = dict(name="StandardAppContext", generics="<TCore, TPorts>", fields=fields,
                    plainConstructor=dict(constant=True, docs=["Constructs a context."]))
        target = "app/sdk_app_context"
        source = API["render"](dict(target=target, records=[item]))
        self.assertIn("impl<TCore, TPorts> StandardAppContext<TCore, TPorts>", source)
        self.assertIn("pub const fn new(core: TCore, ports: TPorts) -> Self { Self { core, ports } }", source)
        for invalid in [fields[:1], fields[::-1], fields * 2, [fields[0], fields[0]],
                        [fields[0] | dict(exposed=True), fields[1]],
                        [fields[0] | dict(rustType="TPorts"), fields[1]]]:
            with self.subTest(fields=invalid), self.assertRaises(ValueError):
                API["plain_constructor"](target, item | dict(fields=invalid))
        for change in [dict(generics="<TPorts, TCore>"), dict(name="TenantDataKey"),
                       dict(constraints=["TCore: Clone"])]:
            with self.subTest(change=change), self.assertRaises(ValueError):
                API["plain_constructor"](target, item | change)
        with self.assertRaises(ValueError):
            API["plain_constructor"]("server/sdk_grpc_interceptors", item)
        policy = dict(name="GrpcAuthenticationInterceptor", generics="<Policy>",
                      fields=[dict(name="policy", rustType="Policy")], plainConstructor=dict(constant=False))
        source = API["render"](dict(target="server/sdk_grpc_interceptors", records=[policy]))
        self.assertIn("pub fn new(policy: Policy) -> Self { Self { policy } }", source)
        self.assertNotIn("pub policy:", source)

    def test_constructor_presence_is_independent_of_documentation(self):
        record = dict(name="StandardAppCore", generics="<TState>", fields=[dict(name="state", rustType="TState")])
        target = "app/sdk_app_core"
        for docs in [{}, dict(docs=[]), dict(docs=[""]), dict(docs=["New description."])]:
            item = record | dict(metadata=docs)
            self.assertNotIn("fn new(", API["render"](dict(target=target, records=[item])))
            for constant in [True, False]:
                declared = item | dict(plainConstructor=docs | dict(constant=constant))
                expected = "pub const fn" if constant else "pub fn"
                source = API["render"](dict(target=target, records=[declared]))
                self.assertIn(expected + " new(state: TState) -> Self { Self { state } }", source)
            with self.assertRaises(ValueError):
                API["plain_constructor"](target, item | dict(plainConstructor=docs))

    def test_concrete_signature_preserves_exact_feature(self):
        op = dict(name="enable", receiver="self", result="Self")
        target = "const _: fn(Server) -> Server = Server::enable;"
        self.assertEqual(API["signature_check"](op, "Server"), target)
        for feature in ("http", "http3", "mtls", "mcp-oauth", "tonic-grpc"):
            guard = "SERVER_FEATURE_" + feature.upper().replace("-", "_")
            check = API["signature_check"](op | dict(serverFeature=guard), "Server")
            self.assertEqual(check, f'#[cfg(feature = "{feature}")]\n{target}')
        gated = op | dict(serverFeature="SERVER_FEATURE_HTTP3")
        complex_op = gated | dict(result="Result<Self, Option<Vec<Failure>>>")
        check = API["signature_check"](complex_op, "Server")
        self.assertNotIn("type ", check)
        self.assertEqual(check.count("#[cfg("), 1)
        for invalid in [dict(serverFeature="SERVER_FEATURE_UNSPECIFIED"), dict(serverFeature="http"),
                        dict(serverFeature="SERVER_FEATURE_OTHER"), dict(asynchronous=True),
                        dict(generics="<T>"), dict(result="impl Future"), dict(copyField="value")]:
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                API["signature_check"](gated | invalid, "Server")
        with self.assertRaises(ValueError):
            API["operation"](gated, member=True, abstract=True)

    def test_transport_exports_are_closed_and_module_specific(self):
        health = dict(target="server/sdk_grpc_health", transportExports=["TRANSPORT_EXPORT_HEALTH_REPORTER"])
        self.assertIn("pub use tonic_health::server::health_reporter;", API["render"](health))
        ws = dict(target="server/sdk_http_websocket", transportExports=["TRANSPORT_EXPORT_WEB_SOCKET_MESSAGE"])
        self.assertIn("Message as WebSocketMessage", API["render"](ws))
        for names in [ws["transportExports"], health["transportExports"] * 2,
                      ["TRANSPORT_EXPORT_UNSPECIFIED"], ["axum::*"]]:
            with self.subTest(names=names), self.assertRaises(ValueError):
                API["render"](health | dict(transportExports=names))

    def test_constant_types_and_constructor_arguments(self):
        duration = dict(name="TIMEOUT", rustType="Duration", durationSeconds="30")
        header = dict(name="X_TRACE_ID", rustType="HeaderName", headerName="x-trace-id")
        limit = dict(name="DEFAULT_HTTP_HEADER_COUNT_LIMIT", rustType="HttpHeaderCountLimit",
                     limitSource="DEFAULT_HTTP_HEADER_COUNT_LIMIT_VALUE")
        flag = dict(name="ENABLED", rustType="bool", flag=False)
        for item, expected in [(duration, "Duration::from_secs(30)"), (flag, "false"),
                               (header, 'HeaderName::from_static("x-trace-id")'),
                               (limit, "HttpHeaderCountLimit(DEFAULT_HTTP_HEADER_COUNT_LIMIT_VALUE)")]:
            self.assertIn(expected, API["constant"](item))
            with self.assertRaises(ValueError):
                API["constant"](item | dict(rustType="String"))
        for invalid in ["", "UPPERCASE", "x\nfield", 'x");', "a" * 128]:
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                API["constant"](header | dict(headerName=invalid))
        for seconds in ["0", "-1", "1 + 2", str(2**64)]:
            with self.subTest(seconds=seconds), self.assertRaises(ValueError):
                API["constant"](duration | dict(durationSeconds=seconds))
        for invalid in [limit | dict(limitSource="OTHER_VALUE"), limit | dict(rustType="TaskSetCapacity"),
                        limit | dict(name="X", limitSource="X_VALUE"), flag | dict(flag="false")]:
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                API["constant"](invalid)

    def test_rust_rejects_invalid_limit_initializers(self):
        families = [
            ("TaskSetCapacity", "DEFAULT_BACKGROUND_TASK_CAPACITY", "MAX_BACKGROUND_TASK_CAPACITY"),
            ("RuntimeConcurrencyLimit", "DEFAULT_HTTP_IN_FLIGHT_REQUEST_LIMIT", "MAX_IN_FLIGHT_REQUEST_LIMIT"),
            ("HttpHeaderCountLimit", "DEFAULT_HTTP_HEADER_COUNT_LIMIT", "MAX_HTTP_HEADER_COUNT_LIMIT"),
            ("HttpHeaderBytesLimit", "DEFAULT_HTTP_HEADER_BYTES_LIMIT", "MAX_HTTP_HEADER_BYTES_LIMIT"),
        ]
        with tempfile.TemporaryDirectory() as directory:
            for default, maximum in [(1, 8), (8, 8), (0, 8), (9, 8), (1, 0)]:
                declarations = []
                for ty, name, bound in families:
                    declarations.extend([
                        f"pub struct {ty}(usize);",
                        f"const {name}_VALUE: usize = {default};",
                        f"const {bound}_VALUE: usize = {maximum};",
                        API["constant"](dict(name=name, rustType=ty, limitSource=name + "_VALUE")),
                    ])
                    if ty in {"TaskSetCapacity", "RuntimeConcurrencyLimit"}:
                        limit = dict(name=bound, rustType=ty, limitSource=bound + "_VALUE")
                        declarations.append(API["constant"](limit))
                declarations.append(
                    "impl RuntimeConcurrencyLimit { const fn new_unchecked(n: usize) -> Self { Self(n) } }"
                )
                result = subprocess.run(
                    ["rustc", "--crate-type=lib", "--emit=metadata", "--edition=2024", "-"],
                    cwd=directory, input="\n".join(declarations), capture_output=True, text=True, timeout=30,
                )
                with self.subTest(default=default, maximum=maximum):
                    if 0 < default <= maximum:
                        self.assertEqual(result.returncode, 0, result.stderr)
                    else:
                        self.assertNotEqual(result.returncode, 0)
                        expected = len(families) + (2 if maximum == 0 else 0)
                        self.assertEqual(result.stderr.count("error[E0080]"), expected, result.stderr)

    def test_fixed_array_lengths_and_must_use_diagnostics(self):
        for ty in ["[u8; CAPACITY]", "[u8; 32]"]:
            self.assertEqual(API["expression"](ty), ty)
        for ty in ["[u8; choose()]", "[u8; N]; pub", "[u8; A + B]", "[u8; N::SIZE]"]:
            with self.subTest(ty=ty), self.assertRaises(ValueError):
                API["expression"](ty)
        meta = dict(mustUseReason="enforce this decision")
        self.assertEqual(API["attributes"](dict(metadata=meta)), '#[must_use = "enforce this decision"]\n')
        for extra in [dict(mustUse=True), dict(mustUseReason='x"]'), dict(mustUseReason="x\ny")]:
            with self.subTest(extra=extra), self.assertRaises(ValueError):
                API["attributes"](dict(metadata=meta | extra))

    def test_diagnostic_templates_restrict_names_and_types(self):
        item = dict(fields=[dict(name="reason", rustType="ConfigErrorReason"),
                            dict(name="field", rustType="ConfigField"),
                            dict(name="min", rustType="u32"), dict(name="value", rustType="u32")])
        text = "invalid {field:?}: {reason} (minimum {min})"
        self.assertEqual(error_text(item, text), text)
        for invalid in ["{value}", "{tenant}", "{reason:#?}", "{{field:?}}", 'invalid"\n', "{max}"]:
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                error_text(item, invalid)
        for ty in ["String", "PayloadReason", "SecretString"]:
            with self.subTest(ty=ty), self.assertRaises(ValueError):
                error_text(dict(fields=[dict(name="reason", rustType=ty)]), "{reason}")
        for invalid in ["{reason:?}", "{field}", "{min:?}", "{field:x}"]:
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                error_text(item, invalid)
        with self.assertRaises(ValueError):
            error_text(dict(fields=item["fields"] * 2), "{reason}")

    def test_typed_document_binding_and_mismatched_json_owner(self):
        op = dict(name="upsert_document", generics="<T>", constraints=["T: serde::Serialize + ?Sized"],
                  parameters=[dict(name="document", rustType="&T", typesenseDocument=True)])
        self.assertIn("super::request_body::encode(document)?", API["operation"](op))
        with self.assertRaises(ValueError):
            API["operation"](op | dict(name="another_call"))
        with self.assertRaises(ValueError):
            API["render"](dict(records=[dict(name="Other")], jsonBinding="NATIVE_JSON_BINDING_TEST_REQUEST"))

    def test_call_preserves_ownership_and_awaits_the_adapter(self):
        operation = dict(name="send", receiver="&mut self", asynchronous=True,
                         parameters=[dict(name="body", rustType="Zeroizing<Vec<u8>>")], result="Result<(), Failure>")
        source = API["operation"](operation, member=True)
        self.assertIn("async fn send(&mut self, body: Zeroizing<Vec<u8>>)", source)
        self.assertIn("self.send_impl(body).await", source)
        self.assertNotIn("clone", source)
        for change in [dict(constant=True), dict(receiver="other"), dict(parameters=operation["parameters"] * 2)]:
            with self.assertRaises(ValueError):
                API["operation"](operation | change, member=True)

    def test_private_storage_and_read_only_access(self):
        record = dict(name="Handle", fields=[dict(name="token", rustType="SecretString")])
        self.assertNotIn("pub token", API["record"](record))
        read = dict(name="token", receiver="&self", borrowField="token", result="&SecretString")
        self.assertIn("&self.token", API["operation"](read, member=True))
        with self.assertRaises(ValueError):
            API["operation"](read)
        with self.assertRaises(ValueError):
            API["record"](record | dict(fields=record["fields"] + [dict(rustType="u32")]))

    def test_visibility_and_wasm_names(self):
        field = dict(name="handle", rustType="Handle", parentVisible=True)
        item = dict(name="Connection", fields=[field])
        self.assertIn("pub(super) handle", API["record"](item))
        with self.assertRaises(ValueError):
            API["record"](item, variant=True)
        with self.assertRaises(ValueError):
            API["record"](dict(name="Connection", fields=[field | dict(exposed=True)]))
        with self.assertRaises(ValueError):
            API["attributes"](dict(metadata=dict(jsName="bad-name")))
        self.assertIn("js_name = inspectRequest", API["attributes"](dict(metadata=dict(jsName="inspectRequest"))))

    def test_worker_boundary_rejects_unvalidated_values(self):
        fetch = dict(name="fetch", metadata=dict(jsName="fetch"), asynchronous=True,
                     parameters=[dict(name="request", rustType="web_sys::Request"),
                                 dict(name="bindings", rustType="JsValue", unknownJsValue=True)],
                     result="Result<web_sys::Response>")
        self.assertIn("bindings: unknown", API["worker_adapter"](dict(functions=[fetch])))
        self.assertIn('unchecked_param_type = "unknown"', API["operation"](fetch))
        with self.assertRaises(ValueError):
            API["operation"](fetch | dict(metadata={}))
        fetch["parameters"][1].pop("unknownJsValue")
        with self.assertRaises(ValueError):
            API["worker_adapter"](dict(functions=[fetch]))

    def test_app_binding_preserves_private_context_and_unique_dispatch(self):
        context = dict(name="context", rustType="ExampleAppContext")
        adapter = dict(name="Adapter", fields=[context])
        binding = dict(name="connect", adapter=adapter, constructorDoc="Create a Connect adapter.")
        module = dict(target="example/sdk_app_bindings", appBindings=[binding])
        source = API["render"](module)
        self.assertIn("pub const fn new(context: ExampleAppContext)", source)
        self.assertNotIn("pub context:", source)
        for change in [dict(appBindings=[binding, binding]), dict(target="server/sdk_app_bindings")]:
            with self.assertRaises(ValueError):
                API["render"](module | change)
        context["exposed"] = True
        with self.assertRaises(ValueError):
            API["render"](module)

    def test_facade_kit_names_and_features_are_checked(self):
        kit = dict(name="server", documentation="Server.", feature="native-server")
        self.assertIn("pub use reallyme_server_kit as server;", API["render"](dict(kits=[kit])))
        for invalid in [dict(name="other::kit"), dict(feature='x")]')]:
            with self.assertRaises(ValueError):
                API["render"](dict(kits=[kit | invalid]))

    def test_concrete_operations_have_only_a_compile_time_binding(self):
        param = dict(name="value", rustType="&str")
        op = dict(name="parse", parameters=[param], result="Result<Self, ParseError>")
        owner = dict(owner="Handle", operations=[op])
        source = API["render"](dict(implementations=[owner]))
        self.assertEqual(source, "const _: fn(&str) -> Result<Handle, ParseError> = Handle::parse;")
        self.assertEqual(API["signature_check"](dict(name="len", receiver="&self", result="usize"), "Handle"),
                         "const _: fn(&Handle) -> usize = Handle::len;")
        self.assertEqual(API["signature_check"](dict(name="start")), "const _: fn() = self::start;")
        generic = dict(name="new", result="Self", parameters=[dict(name="value", rustType="impl Into<String>")])
        self.assertIsNone(API["signature_check"](generic, "Handle"))
        for change in [dict(parameters=[param, param]), dict(receiver="other"), dict(name="foo;")]:
            with self.assertRaises(ValueError):
                API["signature_check"](op | change, "Handle")
        long = op | dict(parameters=[dict(name=f"p{i}", rustType="usize") for i in range(6)])
        self.assertIn("const _: HandleParseSignature = Handle::parse;", API["signature_check"](long, "Handle"))
        nested = op | dict(parameters=[dict(name="input", rustType="Arc<Vec<Option<u8>>>")])
        self.assertIn("type HandleParseSignature =", API["signature_check"](nested, "Handle"))
        borrowed = op | dict(receiver="&self", result="Result<Vec<&Field>, ParseError>")
        self.assertIsNone(API["signature_check"](borrowed, "Handle"))
        for change in [dict(asynchronous=True), dict(generics="<T>"), dict(result="impl Iterator")]:
            self.assertIsNone(API["signature_check"](op | change, "Handle"))

    def test_string_constants_cannot_escape_rust_literals(self):
        field = dict(name="LABEL", rustType="&'static str")
        source = API["constant"](field | dict(text='a"b\\c'))
        self.assertIn(r'"a\"b\\c"', source)
        for value in ["\n", "\0", "\u202e", "\x7f"]:
            with self.assertRaises(ValueError):
                API["constant"](field | dict(text=value))

    def test_invalid_declarations_and_unapproved_derives(self):
        for value in ["u8; pub fn f()", "#[test]", "include!(path)", "unsafe fn()", "T\n", "T" * 513]:
            with self.subTest(value=value), self.assertRaises(ValueError):
                API["expression"](value)
        for meta in [dict(derives=["Unknown"]), dict(derives=["Clone", "Clone"]), dict(docs=["a\nb"]),
                     dict(error="account {account}"), dict(error="{payload:?}")]:
            with self.subTest(meta=meta), self.assertRaises(ValueError):
                API["attributes"](dict(metadata=meta))
        with self.assertRaises(ValueError):
            API["render"]({})
        with self.assertRaises(ValueError):
            API["constant"](dict(name="LIMIT", rustType="usize", reference="load()"))


if __name__ == "__main__":
    unittest.main()
