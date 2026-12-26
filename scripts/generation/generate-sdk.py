# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Compile native SDK file options into declarations and typed adapter calls."""

from pathlib import Path
import re
import subprocess
import sys

from buf_descriptors import read_descriptor_set
from sdk_declarations import attributes, constant, expression, identifier, optional, record

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = "reallyme.platform.sdk.v1"
TARGETS = {
    "connectrpc": "conformance/contracts/vendor/connectrpc",
    "worker": "workers/example",
    "platform": "crates/platform",
    "app": "kits/app",
    "foundationdb": "kits/foundationdb",
    "mcp": "kits/mcp",
    "postgres": "kits/postgres",
    "server": "kits/server",
    "example": "apps/example/contract",
    "hsm": "kits/hsm",
    "hsm_connect": "kits/hsm/connect",
    "nats": "kits/nats",
    "s3": "kits/s3",
    "typesense": "kits/typesense",
    "valkey": "kits/valkey",
}
HEADER = """// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

"""


def checked_parameters(item):
    params = item.get("parameters", [])
    args = [identifier(arg["name"]) for arg in params]
    if len(args) != len(set(args)) or "self" in args:
        raise ValueError("ambiguous parameter")
    return params, args


def operation(item, *, member=False, abstract=False):
    if "serverFeature" in item:
        raise ValueError("feature guards require a concrete signature")
    name = identifier(item["name"])
    receiver = item.get("receiver")
    if receiver and (not member or not re.fullmatch(r"(?:&(?:'[a-z]+ )?(?:mut )?)?self", receiver)):
        raise ValueError("invalid method receiver")
    params, args = checked_parameters(item)
    signature = attributes(item) + ("" if abstract else "pub ")
    if item.get("asynchronous") and item.get("constant"):
        raise ValueError("invalid calling convention")
    if item.get("asynchronous"):
        signature += "async "
    if item.get("constant"):
        signature += "const "
    arguments = [receiver] if receiver else []
    for arg, parameter in zip(args, params, strict=True):
        prefix = ""
        if parameter.get("unknownJsValue"):
            if "jsName" not in item.get("metadata", {}) or parameter["rustType"] != "JsValue":
                raise ValueError("unknown JS values require an untyped Wasm parameter")
            prefix = '#[wasm_bindgen(unchecked_param_type = "unknown")] '
        arguments.append(f'{prefix}{arg}: {expression(parameter["rustType"])}')
    signature += "fn " + name + optional(item, "generics") + "(" + ", ".join(arguments) + ")"
    signature += optional(item, "result", " -> ") + optional(item, "constraints", " where ")
    if abstract:
        return signature + ";"
    if "setField" in item:
        arg, = args
        if receiver != "self" or item.get("result") != "Self":
            raise ValueError("builder must transfer ownership")
        signature = signature.replace("(self,", "(mut self,")
        body = f'self.{identifier(item["setField"])} = {arg};\nself'
    elif "borrowField" in item or "copyField" in item:
        if not receiver or args:
            raise ValueError("invalid native accessor")
        key = "borrowField" if "borrowField" in item else "copyField"
        field = item[key]
        body = ("&" if key == "borrowField" else "") + "self." + ("0" if field == "0" else identifier(field))
    else:
        qualifier = "self." if receiver else "Self::" if member else ""
        # A return-only generic cannot always be inferred behind an adapter.
        generic = ""
        if "generics" in item:
            parameters = item["generics"].removeprefix("<").removesuffix(">")
            types = [identifier(value.split(":")[0].strip()) for value in parameters.split(",")
                     if not value.strip().startswith("'")]
            if types:
                generic = "::<" + ", ".join(types) + ">"
        values = []
        for arg, parameter in zip(args, params, strict=True):
            if parameter.get("typesenseDocument"):
                if name != "upsert_document" or parameter["rustType"] != "&T":
                    raise ValueError("invalid document encoder")
                values.append(f"super::request_body::encode({arg})?")
                generic = ""
            else:
                values.append(arg)
        body = qualifier + name + "_impl" + generic + "(" + ", ".join(values) + ")"
        if item.get("asynchronous"):
            body += ".await"
    return signature + " {\n" + body + "\n}"


JSON_BINDINGS = {
    "NATIVE_JSON_BINDING_APP_JSONC": ("AppConfigParseError", """/// Parses a host-provided JSONC app config string into a typed config document.
///
/// This helper never reads files and never includes raw config text in errors.
/// Hosts are responsible for obtaining the string from a file, env/secret
/// manager, or platform config object.
pub fn parse_jsonc_config<T>(value: &str) -> Result<T, AppConfigParseError>
where
    T: DeserializeOwned,
{
    let stripped = Zeroizing::new(strip_jsonc_comments(value)?);
    validate_unique_object_keys(stripped.as_str())
        .map_err(|_| AppConfigParseError::new(AppConfigParseErrorReason::InvalidJson))?;
    serde_json::from_str(stripped.as_str())
        .map_err(|_| AppConfigParseError::new(AppConfigParseErrorReason::InvalidJson))
}"""),
    "NATIVE_JSON_BINDING_TEST_REQUEST": ("TestRequest", """impl TestRequest {
    /// Serializes a JSON body without exceeding the configured body budget.
    pub fn json(mut self, value: &impl serde::Serialize) -> Self {
        let result = SensitiveBody::new(self.maximum).and_then(|mut body| {
            serde_json::to_writer(&mut body, value).map_err(|error| {
                match error.io_error_kind() {
                    Some(std::io::ErrorKind::FileTooLarge) => TestHttpErrorReason::BodyTooLarge,
                    _ => TestHttpErrorReason::InvalidJson,
                }
            })?;
            Ok(body)
        });
        self.set_body(result);
        self.add_header(http::header::CONTENT_TYPE, "application/json")
    }
}"""),
    "NATIVE_JSON_BINDING_TEST_RESPONSE": ("TestResponse", """impl TestResponse {
    /// Decodes a JSON response into the requested type.
    pub fn json<T: serde::de::DeserializeOwned>(&self) -> Result<T, TestHttpErrorReason> {
        serde_json::from_slice(&self.body).map_err(|_| TestHttpErrorReason::InvalidJson)
    }
}"""),
    "NATIVE_JSON_BINDING_WORKER_RESPONSE": ("Response", """impl Response {
    /// Encodes a bounded ProtoJSON/serde value with status 200.
    pub fn from_json(value: &impl serde::Serialize) -> Result<Self> {
        Self::json_with_status(value, 200)
    }

    /// Encodes a JSON response without retaining plaintext in freed growth buffers.
    pub fn json_with_status(value: &impl serde::Serialize, status: u16) -> Result<Self> {
        let mut writer = JsonBody {
            bytes: Zeroizing::new(Vec::new()),
        };
        writer
            .bytes
            .try_reserve_exact(MAX_JSON_RESPONSE_BYTES)
            .map_err(|_| WorkerHttpErrorReason::AllocationFailed)?;
        serde_json::to_writer(&mut writer, value)
            .map_err(|_| WorkerHttpErrorReason::SerializationFailed)?;
        ResponseBuilder::new()?
            .with_header("content-type", "application/json")?
            .with_status(status)
            .fixed_sensitive(writer.bytes)
    }
}"""),
}


def app_bindings(bindings):
    # Generate concrete signatures in the owning adapter. A dependency from
    # the contract back into the application would create a crate cycle.
    lines = [
        "/// Bind an example application operation to its typed contract.",
        "#[macro_export]",
        "macro_rules! bind_example_api {",
    ]
    seen = set()
    for binding in bindings:
        name = identifier(binding["name"])
        if name in seen:
            raise ValueError("duplicate example API binding")
        seen.add(name)
        lines.append(f"({name}) => {{")
        if "function" in binding:
            lines.append(operation(binding["function"]))
        else:
            adapter = binding["adapter"]
            context, = adapter["fields"]
            if context != {"name": "context", "rustType": "ExampleAppContext"}:
                raise ValueError("app adapters must retain a private context")
            lines.extend([record(adapter), "impl " + identifier(adapter["name"]) + " {",
                          attributes({"metadata": {"docs": [binding["constructorDoc"]]}}),
                          "pub const fn new(context: ExampleAppContext) -> Self { Self { context } }", "}"])
        lines.append("};")
    return "\n".join([*lines, "}"])


def signature_check(item, owner=None):
    check = concrete_signature(item, owner)
    if "serverFeature" not in item:
        return check
    feature = {
        "SERVER_FEATURE_HTTP": "http",
        "SERVER_FEATURE_HTTP3": "http3",
        "SERVER_FEATURE_MTLS": "mtls",
        "SERVER_FEATURE_MCP_OAUTH": "mcp-oauth",
        "SERVER_FEATURE_TONIC_GRPC": "tonic-grpc",
    }.get(item["serverFeature"])
    # Unsupported forms must not fall back to an unconditional implementation.
    if not feature or not check or not check.startswith("const _: fn"):
        raise ValueError("unsupported gated signature")
    return f'#[cfg(feature = "{feature}")]\n{check}'


def concrete_signature(item, owner=None):
    # Bind concrete operations at compile time without a second callable layer.
    # Generic methods and opaque futures cannot use a single fn pointer. Keep
    # those declarations, generated field accessors and Wasm exports explicit.
    if item.get("metadata", {}).get("jsName") or any(key in item for key in (
            "copyField", "setField", "borrowField", "generics", "constraints", "asynchronous")):
        return None
    if owner and not re.fullmatch(r"[A-Z]\w*", owner):
        return None
    params, _ = checked_parameters(item)
    if any(param.get("unknownJsValue") or param.get("typesenseDocument") for param in params):
        return None
    attributes(item)
    types = [expression(param["rustType"]) for param in params]
    result = item.get("result", "")
    # Keep word boundaries intact when the first input follows a named result.
    if any(re.search(r"\b(?:impl|fn|dyn)\b|[+?]", ty) for ty in [result, *types]):
        return None
    # Method elision ties a borrowed return to self even with other references.
    # A function pointer would need an explicit lifetime for that relationship.
    if "&" in result and any("&" in param for param in types):
        return None
    if receiver := item.get("receiver"):
        if not owner or receiver not in ("self", "&self", "&mut self"):
            raise ValueError("unsupported native receiver")
        types.insert(0, receiver.replace("self", owner))
    signature = "(" + ", ".join(types) + ")" + optional(item, "result", " -> ")
    if owner:
        signature = re.sub(r"\bSelf\b", owner, signature)
    name = identifier(item["name"])
    target = f'{owner or "self"}::{name}'
    # A named, private signature keeps long argument lists readable and
    # lets the compiler report which operation changed at the binding site.
    # A feature-bound type may not exist outside its feature. Keep the whole
    # signature under one guard instead of introducing an unconditional alias.
    complex_type = len(types) >= 4 or signature.count("<") >= 3 or "<(" in signature
    if complex_type and "serverFeature" not in item:
        operation_name = "".join(part.capitalize() for part in name.split("_"))
        alias = f"{owner or ''}{operation_name}Signature"
        return f"type {alias} = fn{signature};\nconst _: {alias} = {target};"
    return f"const _: fn{signature} = {target};"


def transport_exports(module):
    names = module.get("transportExports", [])
    if not names:
        return []
    approved = {
        "server/sdk_grpc_health": {
            "GRPC_HEALTH_SERVING_STATUS": "tonic_health::ServingStatus as GrpcHealthServingStatus",
            "GRPC_HEALTH_REPORTER": "tonic_health::server::HealthReporter as GrpcHealthReporter",
            "HEALTH_REPORTER": "tonic_health::server::health_reporter",
        },
        "server/sdk_http_websocket": {
            "CLOSE_FRAME": "axum::extract::ws::CloseFrame",
            "WEB_SOCKET_MESSAGE": "axum::extract::ws::Message as WebSocketMessage",
            "WEB_SOCKET": "axum::extract::ws::WebSocket",
            "WEB_SOCKET_UPGRADE": "axum::extract::ws::WebSocketUpgrade",
            "WEB_SOCKET_CLOSE_CODE": "axum::extract::ws::close_code as websocket_close_code",
        },
    }
    exports = {"TRANSPORT_EXPORT_" + k: v for k, v in approved.get(module["target"], {}).items()}
    if len(set(names)) != len(names) or not set(names) <= exports.keys():
        raise ValueError("invalid transport export")
    return [f"pub use {exports[name]};" for name in names]


def plain_constructor(target, item):
    # Validated records must always pass through their Rust constructors.
    # Only these containers accept unconstrained, caller-owned type parameters.
    policies = {
        ("app/sdk_app_context", "StandardAppContext"): (("core", "TCore"), ("ports", "TPorts")),
        ("app/sdk_app_core", "StandardAppCore"): (("state", "TState"),),
        ("app/sdk_app_state", "StandardAppState"): (("config", "TConfig"),),
        ("server/sdk_grpc_interceptors", "GrpcAuthenticationInterceptor"): (("policy", "Policy"),),
        ("server/sdk_grpc_interceptors", "GrpcAuthorizationInterceptor"): (("policy", "Policy"),),
    }
    name = item["name"]
    expected = policies.get((target, name))
    fields = item.get("fields", [])
    if not expected or fields != [dict(name=key, rustType=ty) for key, ty in expected]:
        raise ValueError("incompatible direct constructor fields")
    generic = "<" + ", ".join(field["rustType"] for field in fields) + ">"
    if item.get("generics") != generic or item.get("constraints"):
        raise ValueError("incompatible direct constructor parameters")
    constructor = item["plainConstructor"]
    if not isinstance(constructor.get("constant"), bool):
        raise ValueError("direct constructor requires explicit constness")
    docs = attributes({"metadata": {"docs": constructor.get("docs", [])}})
    qualifier = "const " if constructor["constant"] else ""
    arguments = ", ".join(f'{field["name"]}: {field["rustType"]}' for field in fields)
    members = ", ".join(field["name"] for field in fields)
    return (f"impl{generic} {name}{generic} {{\n{docs}"
            f"pub {qualifier}fn new({arguments}) -> Self {{ Self {{ {members} }} }}\n}}")


def label_methods(method):
    # Exhaustive matches also cover enums supplied by the document generator.
    # Leave normalization, aliases and typed error handling in the adapter.
    if (method.get("name") != "as_str" or method.get("receiver") != "self"
            or method.get("result") != "&'static str"
            or set(method) - {"name", "metadata", "constant", "receiver", "result", "labels"}
            or set(method.get("metadata", {})) - {"docs", "mustUse"}):
        raise ValueError("invalid label accessor")
    labels = method["labels"]
    entries = labels.get("entries", [])
    if not entries:
        raise ValueError("empty enum label table")
    variants = set()
    tokens = set()
    forward = []
    reverse = []
    for entry in entries:
        variant = entry.get("variant", "")
        token = entry.get("token", "")
        if not re.fullmatch(r"[A-Z][A-Za-z0-9_]*", variant) or not re.fullmatch(r"[A-Za-z0-9_-]{1,128}", token):
            raise ValueError("invalid enum label")
        if variant in variants or token in tokens:
            raise ValueError("ambiguous enum label")
        variants.add(variant)
        tokens.add(token)
        forward.append(f'Self::{variant} => "{token}",')
        reverse.append(f'"{token}" => Some(Self::{variant}),')
    qualifier = "const " if method.get("constant") else ""
    source = [attributes(method) + f"pub {qualifier}fn as_str(self) -> &'static str {{",
              "match self {", *forward, "}", "}"]
    if labels.get("reverse"):
        source.extend(["pub(super) fn from_label(value: &str) -> Option<Self> {",
                       "match value {", *reverse, "_ => None,", "}", "}"])
    return "\n".join(source)


def render(module):
    if "appBindings" in module:
        if module["target"] != "example/sdk_app_bindings" or len(module) != 2:
            raise ValueError("invalid example API module")
        return app_bindings(module["appBindings"])
    output = transport_exports(module)
    for item in module.get("records", []):
        output.append(record(item))
        if "plainConstructor" in item:
            output.append(plain_constructor(module["target"], item))
    if "jsonBinding" in module:
        owner, codec = JSON_BINDINGS[module["jsonBinding"]]
        if [record["name"] for record in module.get("records", [])] != [owner]:
            raise ValueError("incorrect native JSON binding")
        output.append(codec)
    for kit in module.get("kits", []):
        name = identifier(kit["name"])
        if not re.fullmatch("[a-z][a-z0-9_]*", name):
            raise ValueError("invalid kit name")
        docs = attributes({"metadata": {"docs": [kit["documentation"]]}})
        if "feature" in kit:
            if not re.fullmatch("[a-z][a-z0-9-]*", kit["feature"]):
                raise ValueError("invalid kit feature")
            docs += f'#[cfg(feature = "{kit["feature"]}")]\n'
        output.append(docs + f"pub use reallyme_{name}_kit as {name};")
    for item in module.get("enums", []):
        variants = ",\n".join(record(case, True) for case in item["variants"])
        access = "pub(crate)" if item.get("crateVisible") else "pub"
        output.append(attributes(item) + access + " enum " + identifier(item["name"]) +
                      optional(item, "generics") + " {\n" + variants + "\n}")
    for item in module.get("aliases", []):
        output.append(attributes(item) + "pub type " + identifier(item["name"]) +
                      optional(item, "generics") + " = " + expression(item["rustType"]) + ";")
    for item in module.get("traits", []):
        methods = item.get("operations", [])
        lint = "#[allow(async_fn_in_trait)]\n" if any(m.get("asynchronous") for m in methods) else ""
        error = ""
        if "errorBounds" in item:
            error = "/// Typed policy failure.\ntype Error: " + expression(item["errorBounds"]) + ";\n"
        output.append(attributes(item) + lint + "pub trait " + identifier(item["name"]) +
                      optional(item, "bounds", ": ") + " {\n" + error +
                      "\n".join(operation(m, member=True, abstract=True) for m in methods) + "\n}")
    for item in module.get("implementations", []):
        members = [constant(c) for c in item.get("constants", [])]
        for method in item.get("operations", []):
            if "labels" in method:
                members.append(label_methods(method))
                continue
            check = signature_check(method, item["owner"])
            if check:
                output.append(check)
            else:
                members.append(operation(method, member=True))
        if members:
            output.append("impl" + optional(item, "generics") + " " + expression(item["owner"]) +
                          optional(item, "constraints", " where ") + " {\n" + "\n\n".join(members) + "\n}")
    for fn in module.get("functions", []):
        output.append(signature_check(fn) or operation(fn))
    output.extend(constant(c) for c in module.get("constants", []))
    if not output:
        raise ValueError("empty native module")
    return "\n\n".join(output)


def worker_adapter(module):
    # Worker bindings are supplied by the host. The Wasm declaration and
    # JavaScript adapter must agree before any values cross the boundary.
    fetch, = module["functions"]
    if (fetch["metadata"]["jsName"] != "fetch" or not fetch.get("asynchronous")
            or fetch["result"] != "Result<web_sys::Response>" or fetch["parameters"] != [
                {"name": "request", "rustType": "web_sys::Request"},
                {"name": "bindings", "rustType": "JsValue", "unknownJsValue": True},
            ]):
        raise ValueError("incompatible Worker fetch signature")
    return """import { z } from 'zod';
import { fetch as fetchRequest, initSync } from '../../build/worker.js';
import wasmModule from '../../build/worker_bg.wasm';

initSync({ module: wasmModule });

const bindingsSchema = z.record(z.string(), z.unknown());

export default {
  async fetch(request: Request, bindings: unknown): Promise<Response> {
    const validated = bindingsSchema.safeParse(bindings);
    // Rust validates individual bindings and returns the stable error envelope.
    return fetchRequest(request, validated.success ? validated.data : null);
  },
};
"""


def main():
    outputs = {}
    for schema in read_descriptor_set(sys.stdin.buffer)["file"]:
        if schema["package"] != PACKAGE:
            raise ValueError("unknown native package")
        if schema["name"] == "reallyme/platform/sdk/v1/surface.proto":
            continue
        module = schema["options"][f"[{PACKAGE}.native_module]"]
        crate, name = module["target"].split("/")
        if not re.fullmatch(r"[a-z][a-z0-9_]*", name):
            raise ValueError("invalid SDK module name")
        # Keep the locally maintained adapter separate from the byte-checked
        # upstream ConnectRPC archive and its compatibility patches.
        folder = "src/guarded/generated" if crate == "connectrpc" else "src/generated/native"
        path = ROOT / TARGETS[crate] / folder / (name + ".rs")
        if path in outputs:
            raise ValueError("duplicate SDK module")
        header = HEADER + f"// Generated from {schema['name']}. Do not edit.\n\n"
        if crate == "connectrpc":
            header = header.replace("MIT OR Apache-2.0", "Apache-2.0")
        if module["target"] == "worker/sdk_fetch":
            outputs[path.parent.parent / "fetch.ts"] = header + worker_adapter(module)
            outputs[path.parent.parent / "wasm.d.ts"] = header + """declare module '*.wasm' {
  const wasmModule: WebAssembly.Module;
  export default wasmModule;
}
"""
        source = header + render(module)
        outputs[path] = subprocess.run(["rustfmt", "--edition", "2024", "--emit", "stdout"],
                                       input=source, text=True, stdout=subprocess.PIPE, check=True).stdout
    if not outputs:
        raise ValueError("missing native modules")
    for path, source in outputs.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(source, encoding="utf-8")


if __name__ == "__main__":
    main()
