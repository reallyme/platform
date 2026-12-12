// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0
import {
  CallToolResultSchema,
  JSONRPC_VERSION,
  JSONRPCMessageSchema,
} from '@modelcontextprotocol/sdk/types.js';
import { RequestValidation } from './src/generated/reallyme/platform/mcp/v1/request_validation_pb.js';
const rejection = {
  origin: [403, -32000, 'Origin is not allowed'],
  method: [405, -32000, 'Method not allowed'],
  accept: [406, -32000, 'Unsupported Accept header'],
  contentType: [415, -32000, 'Expected application/json'],
  protocolVersion: [400, -32000, 'Invalid MCP protocol version'],
  size: [413, -32000, 'Request body too large'],
  json: [400, -32700, 'Invalid JSON'],
  request: [400, -32600, 'Invalid request'],
  internal: [500, -32603, 'Internal error'],
};
export function reject(reason, profile) {
  const [status, code, message] = rejection[reason];
  const body = { jsonrpc: JSONRPC_VERSION, error: { code, message } };
  const headers = new Headers({ 'cache-control': 'no-store' });
  if (reason === 'method')
    headers.set('allow', profile === 'stateless' ? 'POST' : 'GET, POST, DELETE');
  return Response.json(body, { status, headers });
}
function validOrigin(value) {
  if (value.length > 512) return false;
  try {
    const url = new URL(value);
    return (url.protocol === 'https:' || url.protocol === 'http:') && url.origin === value;
  } catch {
    return false;
  }
}
function acceptedMedia(value, expected) {
  const [type, ...params] = value.split(';');
  return (
    type?.trim().toLowerCase() === expected &&
    params.every((param) => /^q=(?:1(?:\.0{0,3})?|0\.(?!0*$)[0-9]{1,3})$/i.test(param.trim()))
  );
}
function checkHeaders(request, options, profile) {
  const origins = options.allowedOrigins ?? [];
  if (origins.length > 64 || !origins.every(validOrigin)) {
    return { status: 'rejected', response: reject('internal', profile) };
  }
  const origin = request.headers.get('origin');
  if (origin !== null && !origins.includes(origin)) {
    return { status: 'rejected', response: reject('origin', profile) };
  }
  const version = request.headers.get('mcp-protocol-version');
  if (request.method !== 'POST') {
    if (profile === 'stateful' && (request.method === 'GET' || request.method === 'DELETE')) {
      return { status: 'accepted', version, request };
    }
    return { status: 'rejected', response: reject('method', profile) };
  }
  const accept = request.headers.get('accept')?.split(',') ?? [];
  if (
    !['application/json', 'text/event-stream'].every((type) =>
      accept.some((value) => acceptedMedia(value, type)),
    )
  ) {
    return { status: 'rejected', response: reject('accept', profile) };
  }
  const [type, ...params] = request.headers.get('content-type')?.split(';') ?? [];
  if (
    type?.trim().toLowerCase() !== 'application/json' ||
    !params.every((param) => /^charset=(?:utf-8|"utf-8")$/i.test(param.trim()))
  ) {
    return { status: 'rejected', response: reject('contentType', profile) };
  }
  if (version?.includes(',')) {
    return { status: 'rejected', response: reject('protocolVersion', profile) };
  }
  // Preserve headers used by host admission or MCP request metadata. Only the
  // two media headers already validated here need normalization for the SDK.
  const headers = new Headers(request.headers);
  headers.set('content-type', 'application/json');
  headers.set('accept', 'application/json, text/event-stream');
  return { status: 'accepted', version, request: new Request(request, { headers }) };
}
async function readBody(stream, bytes) {
  if (stream === null) return { status: 'read', length: 0 };
  const reader = stream.getReader();
  let length = 0;
  try {
    for (;;) {
      const chunk = await reader.read();
      if (chunk.done) return { status: 'read', length };
      if (chunk.value.byteLength > bytes.byteLength - length) {
        // A peer can delay stream cancellation. Let the error response finish independently.
        void reader.cancel().catch(() => undefined);
        return { status: 'size' };
      }
      bytes.set(chunk.value, length);
      length += chunk.value.byteLength;
    }
  } catch {
    return { status: 'json' };
  } finally {
    reader.releaseLock();
  }
}
function inspectBody(bytes, options, limit, profile, header) {
  const result = options.guard.inspectMcpRequest(
    bytes,
    limit,
    profile === 'stateful',
    header.version ?? undefined,
  );
  switch (result) {
    case RequestValidation.MALFORMED_JSON:
      return { status: 'rejected', response: reject('json', profile) };
    case RequestValidation.INVALID_REQUEST:
      return { status: 'rejected', response: reject('request', profile) };
    case RequestValidation.INVALID_PROTOCOL_VERSION:
      return { status: 'rejected', response: reject('protocolVersion', profile) };
    case RequestValidation.TOO_LARGE:
      return { status: 'rejected', response: reject('size', profile) };
    case RequestValidation.ACCEPTED:
    case RequestValidation.INVALID_TOOL_ARGUMENTS:
      break;
    default:
      return { status: 'rejected', response: reject('internal', profile) };
  }
  const message = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
  if (result === RequestValidation.INVALID_TOOL_ARGUMENTS) {
    // Match the SDK envelope while keeping invalid arguments out of operation handlers.
    const frame = JSONRPCMessageSchema.safeParse(message);
    if (
      !frame.success ||
      !('method' in frame.data) ||
      frame.data.method !== 'tools/call' ||
      !('id' in frame.data) ||
      typeof frame.data.params?.name !== 'string'
    ) {
      return { status: 'rejected', response: reject('request', profile) };
    }
    return { status: 'invalid_arguments', id: frame.data.id, name: frame.data.params.name };
  }
  if (!JSONRPCMessageSchema.safeParse(message).success) {
    return { status: 'rejected', response: reject('request', profile) };
  }
  // Pass the original decoded object through so SDK-specific fields still reach
  // the transport. The Rust guard has already rejected ambiguous object keys.
  return { status: 'accepted', request: header.request, message };
}
/** Run after host authentication, before passing a request to either Worker transport profile. */
export async function checkMcpRequest(request, options, profile) {
  try {
    const header = checkHeaders(request, options, profile);
    if (header.status === 'rejected') return header;
    if (request.method !== 'POST') return { status: 'accepted', request: header.request };
    const limit = options.maxRequestBytes ?? options.guard.mcpDefaultRequestBytes();
    if (
      !Number.isSafeInteger(limit) ||
      limit < 1 ||
      limit > options.guard.mcpMaximumRequestBytes()
    ) {
      return { status: 'rejected', response: reject('internal', profile) };
    }
    const bytes = new Uint8Array(limit);
    try {
      const body = await readBody(header.request.body, bytes);
      if (body.status !== 'read')
        return { status: 'rejected', response: reject(body.status, profile) };
      return inspectBody(bytes.subarray(0, body.length), options, limit, profile, header);
    } finally {
      bytes.fill(0);
    }
  } catch {
    return { status: 'rejected', response: reject('internal', profile) };
  }
}
export function withoutCaching(response) {
  const headers = new Headers(response.headers);
  headers.set('cache-control', 'no-store');
  return new Response(response.body, {
    status: response.status,
    statusText: response.statusText,
    headers,
  });
}
export function invalidArgumentsResponse(id, result) {
  const headers = { 'cache-control': 'no-store' };
  if (result !== undefined) {
    const validated = CallToolResultSchema.safeParse(result);
    if (!validated.success || validated.data.isError !== true) {
      return reject('internal', 'stateless');
    }
    const body = { jsonrpc: JSONRPC_VERSION, id, result: validated.data };
    return Response.json(body, { headers });
  }
  const body = {
    jsonrpc: JSONRPC_VERSION,
    id,
    error: { code: -32602, message: 'Invalid parameters' },
  };
  return Response.json(body, { headers });
}
