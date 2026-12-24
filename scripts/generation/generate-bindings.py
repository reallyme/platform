# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Project native API skeletons and independent, compile-only library consumers."""

import json
from pathlib import Path
import re
import sys

from binding_types import bound, identifier, parameter, require, rust_type
from buf_descriptors import read_descriptor_set

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = "reallyme.platform.bindings.v1"
KITS = {"KIT_" + kit.upper(): kit for kit in ("app", "foundationdb", "postgres", "mcp", "server")}
FEATURES = {
    "app": {"native-http", "worker-http"},
    "foundationdb": {"tenant-admin"},
    "postgres": set(),
    "mcp": {"native"},
    "server": {"http", "mtls", "mtls-http2-client", "testing", "websocket", "metrics",
               "webhook", "tonic-grpc", "http3", "mcp-oauth"},
}
QUALIFIERS = {
    "QUALIFIER_SYNC": "",
    "QUALIFIER_CONST": "const ",
    "QUALIFIER_ASYNC": "async ",
    "QUALIFIER_UNSAFE": "unsafe ",
    "QUALIFIER_ASYNC_UNSAFE": "async unsafe ",
}
DERIVES = {f"DERIVE_{name.upper()}": name for name in ("Clone", "Debug", "Copy", "Default")}


def unique(values):
    require(len(set(values)) == len(values))
    return values


def generics(params):
    return "<" + ", ".join(unique(params)) + ">" if params else ""


def predicates(bounds, *, comma=True):
    if not bounds:
        return ""
    return " where " + ", ".join(unique(bounds)) + ("," if comma else "")


def guard(features):
    if not features:
        return ""
    require(all(re.fullmatch("[a-z][a-z0-9-]*", name) for name in unique(features)))
    clauses = [f'feature = "{name}"' for name in features]
    condition = clauses[0] if len(clauses) == 1 else "all(" + ", ".join(clauses) + ")"
    return f"#[cfg({condition})]"


def imports(paths, consumer):
    names = set()
    lines = []
    for path in paths:
        require(re.fullmatch(r"(?:crate|self|)(?:::[a-zA-Z][a-zA-Z0-9_]*)+", path))
        name = path.split("::")[-1]
        require(name not in names)
        names.add(name)
        if re.search(r"(?<!:)\b" + name + r"\b", consumer):
            lines.append(f"use {path};")
    return "\n".join(lines + [consumer, ""])


def evidence(module, declaration, consumer):
    paths = module.get("imports", [])
    result = dict(source=module["source"], declaration=declaration,
                  guard=guard(module.get("features", [])), probe=imports(paths, consumer))
    if "middleware" in module:
        result["scope"] = "module"
    return result


def opaque(module, owner, name, params, bounds):
    spec = owner["opaque"]
    derives = unique([DERIVES[value] for value in spec.get("derives", [])])
    attrs = ""
    if "feature" in spec:
        require(spec["feature"] in module["features"])
        attrs = guard([spec["feature"]]) + " "
    if derives:
        attrs += "#[derive(" + ", ".join(derives) + ")] "
    signature = name + generics(params)
    declaration = attrs + "pub struct " + signature
    if spec.get("tuple"):
        declaration += "()" + predicates(bounds, comma=False) + ";"
    else:
        declaration += predicates(bounds) + " {}"
    consumer = f"fn verify{generics(params)}(value: {signature}) -> {signature}{predicates(bounds)} {{ value }}"
    return evidence(module, declaration, consumer)


def receiver(operation):
    kind = operation["receiver"]
    prefix = ""
    if "lifetime" in operation:
        require(kind in ("RECEIVER_SHARED", "RECEIVER_EXCLUSIVE"))
        lifetime = operation["lifetime"]
        require(parameter(lifetime).startswith("'") and lifetime not in {"'_", "'static"})
        require(lifetime in operation.get("parameters", []))
        prefix = lifetime + " "
    return {
        "RECEIVER_STATIC": "",
        "RECEIVER_SHARED": "&" + prefix + "self",
        "RECEIVER_EXCLUSIVE": "&" + prefix + "mut self",
        "RECEIVER_MOVED": "self",
        "RECEIVER_MOVED_MUTABLE": "mut self",
    }[kind]


def arguments(operation, target):
    mode = receiver(operation)
    declared = []
    inputs = []
    values = []
    if mode:
        require(target)
        declared.append(mode)
        reference = mode[:-4] if mode.startswith("&") else ""
        inputs.append("receiver: " + reference + target)
        values.append("receiver")
    for argument in operation.get("arguments", []):
        name = identifier(argument["name"])
        require(name not in {"self", "receiver"})
        field = name + ": " + rust_type(argument["rustType"])
        declared.append(("mut " if argument.get("mutable") else "") + field)
        inputs.append(field)
        values.append(name)
    clause = ", ".join(declared)
    return clause, inputs, unique(values)


def operation_item(module, op, owner=None):
    require("provided" not in op)
    owner = owner or {}
    name = identifier(op["name"])
    require(re.fullmatch("[a-z][a-z0-9_]*", name))
    qualifier = QUALIFIERS[op["qualifier"]]
    owner_params = [parameter(p) for p in owner.get("parameters", [])]
    owner_bounds = [bound(b) for b in owner.get("bounds", [])]
    target = parameter(owner["name"]) + generics(owner_params) if owner else ""
    params = [parameter(p) for p in op.get("parameters", [])]
    if "inlineBound" in op:
        require(params == [op["inlineBound"]["parameter"]])
        params = [bound(op["inlineBound"])]
    bounds = [bound(b) for b in op.get("bounds", [])]
    clause, inputs, values = arguments(op, target)
    returns = " -> " + rust_type(op["result"]) if "result" in op else ""
    attrs = "#[must_use] " if op.get("mustUse") else ""
    if "unsafe" in qualifier:
        require(module["source"] == "kits/foundationdb/src/fdb/connector.rs")
        require(target == "FoundationDbConnector" and (name, qualifier) in {
            ("connect", "unsafe "), ("connect_and_check", "async unsafe "),
        })
        attrs += "#[allow(unsafe_code)] "
    header = f"{attrs}pub {qualifier}fn {name}{generics(params)}({clause}){returns}{predicates(bounds)}"
    declaration = header + " {}"
    if owner:
        bindings = generics([p for p in owner_params if p != "'_"])
        declaration = f"impl{bindings} {target}{predicates(owner_bounds)} {{ {declaration} }}"

    # An ordinary function lacks method lifetime elision. Anchor returned
    # borrows to the receiver even when the method has other borrowed inputs.
    if receiver(op).startswith("&") and re.search(r"&(?!\s*')|'_\b", returns):
        lifetime = op.get("lifetime")
        if not lifetime:
            lifetime = "'borrow"
            require(lifetime not in owner_params + params)
            inputs[0] = inputs[0].replace("&", "&" + lifetime + " ", 1)
            params = [lifetime] + params
        returns = re.sub(r"&(?!\s*')", "&" + lifetime + " ", returns)
        returns = re.sub(r"'_\b", lifetime, returns)
    check_params = [p for p in owner_params if p != "'_"] + params
    check_params.sort(key=lambda name: not name.startswith("'"))
    result = re.sub(r"\bSelf\b", target, returns)
    if "async" in qualifier:
        result = " -> impl ::std::future::Future<Output = " + (result[4:] or "()") + ">"
    callee = (owner["name"] + "::" if owner else "") + name
    if op.get("explicitParameters"):
        require(params and all(value.isalnum() for value in params))
        callee += "::" + generics(params)
    call = f"{callee}({', '.join(values)})"
    if "unsafe" in qualifier:
        call = "unsafe { " + call + " }"
    consumer = (f"fn verify{generics(check_params)}({', '.join(inputs)}){result}"
                f"{predicates(owner_bounds + bounds)} {{ {call} }}")
    return evidence(module, declaration, consumer)


def middleware(module):
    spec = module["middleware"]
    layer = parameter(spec["layer"])
    service = parameter(spec["service"])
    require(layer.endswith("Layer") and service.endswith("Service"))
    module = dict(module, imports=["self::" + layer, "self::" + service])
    projection = f"<{layer} as ::tower::Layer<S>>::Service"
    check = f"fn verify<S: Clone>(value: {projection}) -> {service}<S> {{ value }}"
    if spec.get("layerDerives"):
        traits = unique([DERIVES[value] for value in spec["layerDerives"]])
        yield evidence(module, f"#[derive({', '.join(traits)})] pub struct {layer} {{}}", check)
    yield evidence(module, f"#[derive(Clone)] pub struct {service}<S> {{}}", check)
    if "completion" not in spec:
        require(not spec.get("cors"))
        return
    future = parameter(spec["completion"])
    require(future.endswith("Future"))
    request = "::axum::http::Request<::axum::body::Body>"
    inner = "S::Future"
    module["imports"].append("self::" + future)
    params = "F"
    if spec.get("cors"):
        params = "F, G"
        inner += ", ::tower_http::cors::ResponseFuture<S::Future>"
    declaration = f"pin_project! {{ pub struct {future}<{params}> {{}} }}"
    # Check the full Layer -> Service -> Future projection by assigning
    # the resulting associated type directly, without calling conversions.
    witness = (f"fn verify<S>(value: <{projection} as ::tower::Service<{request}>>::Future) "
               f"-> {future}<{inner}> where S: ::tower::Service<{request}, "
               "Response = ::axum::response::Response, Error = ::std::convert::Infallible> "
               "+ Clone + Send + 'static, S::Future: Send + 'static { value }")
    yield evidence(module, declaration, witness)


def interface_consumer(spec, signature, params, bounds):
    predicates_clause = predicates(bounds + ["Handler: " + signature])
    if "future" not in spec:
        generic = generics(params + ["Handler"])
        inputs = ["receiver: &Handler"]
        calls = []
        for method in spec["methods"]:
            require(receiver(method) == "&self")
            values = ["receiver"]
            for index, arg in enumerate(method.get("arguments", [])):
                name = f"arg_{len(calls)}_{index}"
                inputs.append(name + ": " + arg["rustType"])
                values.append(name)
            calls.append(f"<Handler as {signature}>::{method['name']}({', '.join(values)});")
        return f"fn verify{generic}({', '.join(inputs)}){predicates_clause} {{ {' '.join(calls)} }}"
    method, = spec["methods"]
    _, inputs, values = arguments(method, "Handler")
    generic = generics(["'a"] + params + ["Handler"])
    # Ask rustc to prove the associated future retains the declared borrow,
    # thread-safety and outcome for every implementation of the trait.
    result = f"Result<{spec['output']}, Handler::Error>"
    call = f"<Handler as {signature}>::{method['name']}({', '.join(values)})"
    error = ("fn check_error<E: ::std::error::Error + Send + Sync + 'static>() {} "
             "check_error::<Handler::Error>();")
    return (f"fn verify{generic}({', '.join(inputs)}) -> impl ::core::future::Future<Output = {result}> "
            f"+ Send + 'a{predicates_clause} {{ {error} {call} }}")


def interface(module, spec):
    name = parameter(spec["name"])
    params = [parameter(value) for value in spec.get("parameters", [])]
    parents = unique(spec["supertraits"])
    require(parents and set(parents) <= {"Send", "Sync", "'static"})
    bounds = [bound(b) for b in spec.get("bounds", [])]
    signature = name + generics(params)
    header = f"pub trait {signature}: {' + '.join(parents)}{predicates(bounds)}"
    members = []
    if "future" in spec:
        future = parameter(spec["future"])
        output = parameter(spec["output"])
        borrows = unique([parameter(t) + ": 'a" for t in spec["outlives"]])
        require(borrows and len(spec["methods"]) == 1)
        members.append("type Error: StdError + Send + Sync + 'static;")
        members.append(f"type {future}<'a>: Future<Output = Result<{output}, Self::Error>> "
                       f"+ Send + 'a where {', '.join(borrows)};")
    else:
        require("output" not in spec and "outlives" not in spec)
    for method in spec["methods"]:
        require(method["qualifier"] == "QUALIFIER_SYNC")
        require(method["receiver"] in {"RECEIVER_SHARED", "RECEIVER_EXCLUSIVE"})
        require(not ({"bounds", "inlineBound", "explicitParameters", "mustUse"} & method.keys()))
        args, _, _ = arguments(method, signature)
        operation = identifier(method["name"])
        if "future" in spec:
            require(method["lifetime"] == "'a" and method["parameters"] == ["'a"])
            require(not method.get("provided") and "result" not in method)
            members.append(f"fn {operation}<'a>({args}) -> Self::{future}<'a>;")
        else:
            require(method["provided"] and "parameters" not in method and "result" not in method)
            members.append(f"fn {operation}({args}) {{}}")
    require(spec["methods"])
    declaration = header + " { " + " ".join(members) + " }"
    check = interface_consumer(spec, signature, params, bounds)
    return evidence(module, declaration, check)


def items(kit, library):
    for spec in library["modules"]:
        require(re.fullmatch(r"[a-z][a-z0-9_]*(?:/[a-z][a-z0-9_]*)*", spec["source"]))
        require(set(spec.get("features", [])) <= FEATURES[kit])
        require(all(not path.startswith("self::") for path in spec.get("imports", [])))
        module = dict(spec, source=f"kits/{kit}/src/{spec['source']}.rs")
        require(any(module.get(key) for key in ("owners", "functions", "middleware", "interfaces")))
        if "middleware" in module:
            require(kit == "server" and spec.get("features") == ["http"])
            require(set(spec) == {"source", "features", "middleware"})
            yield from middleware(module)
        for contract in module.get("interfaces", []):
            yield interface(module, contract)
        for owner in module.get("owners", []):
            require("opaque" in owner or owner.get("methods"))
            if "opaque" in owner:
                yield opaque(module, owner, parameter(owner["name"]),
                             [parameter(p) for p in owner.get("parameters", [])],
                             [bound(b) for b in owner.get("bounds", [])])
            for operation in owner.get("methods", []):
                yield operation_item(module, operation, owner)
        for operation in module.get("functions", []):
            yield operation_item(module, operation)


def generate(descriptors):
    outputs = {}
    seen = set()
    for schema in descriptors["file"]:
        require(schema["package"] == PACKAGE)
        require(re.fullmatch(r"reallyme/platform/bindings/v1/[a-z0-9_]+\.proto", schema["name"]))
        if schema["name"] == "reallyme/platform/bindings/v1/bindings.proto":
            continue
        library = schema["options"][f"[{PACKAGE}.library]"]
        kit = KITS[library["kit"]]
        stem = Path(schema["name"]).stem
        require(re.fullmatch(kit + r"_[a-z0-9_]+", stem))
        path = Path(f"kits/{kit}/src/generated/native/{stem}.native-api.json")
        require(path not in outputs)
        entries = list(items(kit, library))
        require(entries)
        for item in entries:
            key = (item["source"], item["declaration"])
            require(key not in seen)
            seen.add(key)
        outputs[path] = dict(version=1, schema="apps/platform/contract/proto/" + schema["name"],
                             root=f"kits/{kit}/src/lib.rs", items=entries)
    require(outputs)
    return outputs


if __name__ == "__main__":
    for destination, data in generate(read_descriptor_set(sys.stdin.buffer)).items():
        output = ROOT / destination
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
