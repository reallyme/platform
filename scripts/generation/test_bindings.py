# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Check native consumers independently from the library being verified."""

from pathlib import Path
import runpy
import subprocess
import tempfile
import unittest

from binding_types import bound, rust_type

API = runpy.run_path(str(Path(__file__).with_name("generate-bindings.py")))
MODULE = dict(source="metadata/app_name")
OWNER = dict(name="Registry", parameters=["T"])
LOOKUP = dict(name="lookup", receiver="RECEIVER_SHARED", qualifier="QUALIFIER_SYNC",
              arguments=[dict(name="key", rustType="&str")], result="Option<&T>")


def operation(**changes):
    return API["operation_item"](MODULE, LOOKUP | changes, OWNER)


def compile_probe(probe, implementation):
    with tempfile.TemporaryDirectory() as directory:
        source = f"{implementation}\nconst _: () = {{ {probe} }};"
        return subprocess.run(["rustc", "--edition=2024", "--crate-type=lib", "--emit=metadata", "-"],
                              input=source, text=True, capture_output=True, cwd=directory, check=False)


class BindingTests(unittest.TestCase):
    def test_borrow_is_tied_to_receiver_and_not_key(self):
        probe = operation()["probe"]
        self.assertIn("fn verify<'borrow, T>(receiver: &'borrow Registry<T>, key: &str)", probe)
        self.assertIn("Option<&'borrow T>", probe)
        implementation = """
            struct Registry<T>(T);
            impl<T> Registry<T> {
                pub fn lookup(&self, _key: &str) -> Option<&T> { Some(&self.0) }
            }
        """
        result = compile_probe(probe, implementation)
        self.assertEqual(result.returncode, 0, result.stderr)
        for signature in ["&mut self, _key: &str", "&self, _key: &'static str"]:
            invalid = implementation.replace("&self, _key: &str", signature)
            self.assertNotEqual(compile_probe(probe, invalid).returncode, 0)

    def test_explicit_receiver_lifetime_survives_elision(self):
        for result in ["Option<&T>", "Option<&'view T>"]:
            probe = operation(parameters=["'view"], lifetime="'view", result=result)["probe"]
            self.assertIn("fn verify<'view, T>(receiver: &'view Registry<T>", probe)
            self.assertIn("Option<&'view T>", probe)
            self.assertNotIn("'borrow", probe)
        self.assertIn("Option<&'static T>", operation(result="Option<&'static T>")["probe"])
        for changes in [dict(lifetime="'missing"), dict(parameters=["'borrow"]),
                        dict(lifetime="'static", parameters=["'static"]),
                        dict(lifetime="'a", parameters=["'a"], receiver="RECEIVER_MOVED")]:
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                operation(**changes)

    def test_type_grammar_is_bounded_and_excludes_statements(self):
        nested = "Pin<Box<dyn Future<Output = Result<T, E>> + Send + 'a>>"
        self.assertEqual(rust_type(nested), nested)
        for value in ["", "Vec<", "T; pub fn f()", "T //", "include!(x)", "Vec<>",
                      "T #[cfg(test)]", "T {}", "Option<" * 40 + "T" + ">" * 40, "A" * 1025]:
            with self.subTest(value=value), self.assertRaises(ValueError):
                rust_type(value)
        for constraints in [[], ["Send", "Send"], ["Send + Clone"], ["Send;"]]:
            with self.assertRaises(ValueError):
                bound(dict(parameter="T", constraints=constraints))

    def test_ambiguous_or_unsafe_operations_fail_closed(self):
        for changes in [dict(arguments=LOOKUP["arguments"] * 2), dict(name="lookup()"),
                        dict(arguments=[dict(name="receiver", rustType="T")]),
                        dict(qualifier="QUALIFIER_UNSAFE"), dict(parameters=["T"]),
                        dict(provided=True), dict(explicitParameters=True)]:
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                operation(**changes)

    def test_module_paths_imports_and_configuration(self):
        spec = MODULE | dict(owners=[OWNER | dict(methods=[LOOKUP])])
        for changes in [dict(source="../config"), dict(features=["http"]),
                        dict(imports=["self::Registry"]), dict(imports=["::other::Registry;"]),
                        dict(imports=["crate::Registry", "::other::Registry"]),
                        dict(features=["native-http"] * 2)]:
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                list(API["items"]("app", dict(modules=[spec | changes])))
        items = API["items"]("app", dict(modules=[spec | dict(features=["native-http"])]))
        self.assertEqual(next(items)["guard"], '#[cfg(feature = "native-http")]')

    def test_private_storage_and_associated_types(self):
        spec = dict(layer="RouteLayer", service="RouteService", completion="RouteFuture",
                    layerDerives=["DERIVE_CLONE"])
        module = dict(source="http/layers/route", features=["http"], middleware=spec)
        layer, service, future = API["items"]("server", dict(modules=[module]))
        self.assertIn("pub struct RouteLayer {}", layer["declaration"])
        self.assertIn("::tower::Layer<S>>::Service", service["probe"])
        self.assertIn("::tower::Service<", future["probe"])
        self.assertIn("-> RouteFuture<S::Future>", future["probe"])
        self.assertEqual(future["scope"], "module")
        with self.assertRaises(ValueError):
            list(API["items"]("app", dict(modules=[module])))

    def test_associated_future_requires_the_real_error_trait(self):
        method = dict(name="execute", receiver="RECEIVER_SHARED", qualifier="QUALIFIER_SYNC",
                      parameters=["'a"], lifetime="'a")
        spec = dict(name="Execute", supertraits=["Send"], future="Execution",
                    output="Decision", outlives=["Self"], methods=[method])
        probe = API["interface"](MODULE, spec)["probe"]
        implementation = """
            struct Decision;
            trait Execute: Send {
                type Error: std::error::Error + Send + Sync + 'static;
                type Execution<'a>: std::future::Future<Output = Result<Decision, Self::Error>>
                    + Send + 'a where Self: 'a;
                fn execute<'a>(&'a self) -> Self::Execution<'a>;
            }
        """
        result = compile_probe(probe, implementation)
        self.assertEqual(result.returncode, 0, result.stderr)
        for invalid in [implementation.replace("std::error::Error + ", ""),
                        implementation.replace("+ Send + 'a", "+ 'a"),
                        implementation.replace("Result<Decision,", "Result<bool,")]:
            self.assertNotEqual(compile_probe(probe, invalid).returncode, 0)
