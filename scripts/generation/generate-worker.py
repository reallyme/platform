# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

"""Bind the Worker package to the same descriptor as its native request guard."""

from pathlib import Path
import re
import sys

from buf_descriptors import read_descriptor_set

HEADER = """// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/mcp_sdk_wasm.proto. Do not edit.

"""
WASM = {"Box<[u8]>": "Uint8Array", "u32": "number", "i32": "number", "bool": "boolean",
        "Option<String>": "string"}
TYPES = {
    "string", "unknown", "Request", "Response", "AbortSignal", "Implementation", "StatelessTools",
    "StatefulMcpSession", "McpWorkerOptions", "McpOAuthTransport", "Rejection", "Promise<Decision>",
    "Promise<Response>", "Promise<CallToolResult>", "CallToolResult | undefined", "readonly Tool[]",
    "McpOAuthGate | undefined", "Readonly<Record<string, unknown>>",
}
ADAPTERS = {
    "serveStatelessMcp": "serve_stateless_mcp",
    "serveStatefulMcp": "serve_stateful_mcp",
    "createMcpOAuth": "oauth",
}


def _name(value):
    if not re.fullmatch("[A-Za-z][A-Za-z0-9_]*", value):
        raise ValueError("invalid Worker name")
    return value


def _type(value):
    if value not in TYPES:
        raise ValueError("unsupported Worker type")
    return value


def _doc(item):
    text = item.get("description", "")
    if not text.isprintable() or "*/" in text:
        raise ValueError("invalid Worker documentation")
    return f"/** {text} */\n" if text else ""


def _signature(item, method=False):
    args = []
    for parameter in item.get("parameters", []):
        optional = "?" if parameter.get("optional") else ""
        args.append(_name(parameter["name"]) + optional + ": " + _type(parameter["type"]))
    return "(" + ", ".join(args) + ("): " if method else ") => ") + _type(item["result"])


def _guard(functions):
    lines = ["export interface McpWorkerGuard {"]
    for fn in functions:
        name = _name(fn["metadata"]["jsName"])
        parameters = []
        for item in fn.get("parameters", []):
            kind = item["rustType"]
            optional = "?" if kind.startswith("Option<") else ""
            parameters.append(_name(item["name"]) + optional + ": " + WASM[kind])
        lines.append(f"readonly {name}: ({', '.join(parameters)}) => {WASM[fn['result']]};")
    return "\n".join([*lines, "}"])


def _bindings(module):
    spec = module["workerApi"]
    lines = [HEADER, """import type { Message } from '@bufbuild/protobuf';
import type { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js';
import type { CallToolResult, Tool } from '@modelcontextprotocol/sdk/types.js';
import type { z } from 'zod';
import type { WorkerRequestPolicy } from './reallyme/platform/mcp/v1/request_validation_pb.ts';
""", _guard(module["functions"])]
    path = spec["resourceMetadataPath"]
    if not re.fullmatch(r"/\.well-known/[a-z0-9-]+/mcp", path):
        raise ValueError("invalid metadata path")
    lines.append(f"export const mcpResourceMetadataPath = '{path}';")
    reasons = " | ".join("'" + _name(value) + "'" for value in spec["rejection"])
    lines.extend([f"export type Rejection = {reasons};", """
type Subject = string & z.$brand<'IntrospectedSubject'>;
export type Decision = Readonly<{ status: 'granted'; subject: Subject }> | Readonly<{ status: Rejection }>;
export type McpOAuthTransport = (request: Request) => Promise<Response>;
type PolicyFields = Omit<WorkerRequestPolicy, keyof Message>;
export type McpWorkerOptions = Readonly<{ guard: McpWorkerGuard }> & {
  readonly [Field in keyof PolicyFields]?: PolicyFields[Field] extends (infer Item)[]
    ? readonly Item[]
    : Exclude<PolicyFields[Field], undefined>;
};
/** A connected transport owned by the authenticated session. */
export interface StatefulMcpSession {
  readonly transport: WebStandardStreamableHTTPServerTransport;
  readonly streamLimits?: McpEventStreamLimits;
}
"""])
    maximum = spec["maxStreamLimitMs"]
    if not 0 < maximum <= 86_400_000:
        raise ValueError("unsupported stream lifetime")
    lines.append(f"export const maximumMs = {maximum};")
    lines.append("export interface McpEventStreamLimits {")
    defaults = []
    for limit in spec["streamLimits"]:
        name = _name(limit["name"])
        if not 0 < limit["defaultMs"] <= maximum:
            raise ValueError("invalid stream default")
        lines.append(_doc(limit) + f"readonly {name}: number;")
        defaults.append(f"{name}: {limit['defaultMs']}")
    lines.append("}")
    lines.append("export const defaults: McpEventStreamLimits = Object.freeze({" + ", ".join(defaults) + "});")
    for capability in spec["capabilities"]:
        owner = _name(capability["name"])
        lines.append(f"export interface {owner} {{")
        for item in capability["methods"]:
            name = _name(item["name"]) + ("?" if item.get("optional") else "")
            # Function properties preserve strict parameter variance on untrusted tool callbacks.
            method = owner == "McpOAuthGate"
            member = name if method else "readonly " + name + ": "
            lines.append(_doc(item) + member + _signature(item, method) + ";")
        lines.append("}")
    return "\n".join(lines)


def _entrypoint(spec):
    imports = [HEADER, """import type { Implementation } from '@modelcontextprotocol/sdk/types.js';
import type { McpOAuthGate, McpOAuthTransport, McpWorkerOptions, StatefulMcpSession, StatelessTools }
  from './worker_api.ts';"""]
    lines = ["""export type {
  McpEventStreamLimits, McpOAuthGate, McpOAuthTransport, McpWorkerGuard, McpWorkerOptions,
  StatefulMcpSession, StatelessTools
} from './worker_api.ts';
export { mcpResourceMetadataPath } from './worker_api.ts';"""]
    if sorted(op["name"] for op in spec["operations"]) != sorted(ADAPTERS):
        raise ValueError("incomplete Worker API")
    for operation in spec["operations"]:
        name = operation["name"]
        adapter = ADAPTERS[name]
        imports.append(f"import {{ {name} as {name}Impl }} from '../../{adapter}.ts';")
        lines.append(_doc(operation) + f"export const {name}: {_signature(operation)} = {name}Impl;")
    return "\n".join(imports + lines)


def main():
    file, = read_descriptor_set(sys.stdin.buffer)["file"]
    module = file["options"]["[reallyme.platform.sdk.v1.native_module]"]
    if module["target"] != "mcp/sdk_wasm":
        raise ValueError("invalid Worker descriptor")
    root = Path(__file__).resolve().parents[2] / "kits/mcp/worker/src/generated"
    root.mkdir(parents=True, exist_ok=True)
    for name, source in (("worker_api", _bindings(module)), ("index", _entrypoint(module["workerApi"]))):
        (root / (name + ".ts")).write_text(source, encoding="utf-8")


if __name__ == "__main__":
    main()
