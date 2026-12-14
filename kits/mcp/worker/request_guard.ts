// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import {
  type CallToolResult,
  CallToolResultSchema,
  JSONRPC_VERSION,
  type JSONRPCErrorResponse,
  JSONRPCMessageSchema,
  type JSONRPCResultResponse,
} from '@modelcontextprotocol/sdk/types.js';
import { readBody } from './read_body.ts';
import { RequestValidation } from './src/generated/reallyme/platform/mcp/v1/request_validation_pb.ts';

const DEFAULT_BODY_READ_TIMEOUT_MS = 30_000;
const MAXIMUM_BODY_READ_TIMEOUT_MS = 60_000;

/** The generated binding from the Platform MCP request guard. */
export interface McpWorkerGuard {
  readonly inspectMcpRequest: (
    bytes: Uint8Array,
    limit: number,
    stateful: boolean,
    version?: string,
  ) => number;
  readonly mcpDefaultRequestBytes: () => number;
  readonly mcpMaximumRequestBytes: () => number;
}

export interface McpWorkerOptions {
  readonly guard: McpWorkerGuard;
  readonly maxRequestBytes?: number;
  /** Whole-body read deadline from 1 to 60,000 ms. Defaults to 30,000 ms. */
  readonly bodyReadTimeoutMs?: number;
  /** Exact serialized HTTP(S) browser origins. Absent Origin headers may proceed. */
  readonly allowedOrigins?: readonly string[];
}

export type Profile = 'stateless' | 'stateful';

const rejection = {
  origin: [403, -32000, 'Origin is not allowed'],
  method: [405, -32000, 'Method not allowed'],
  accept: [406, -32000, 'Unsupported Accept header'],
  contentType: [415, -32000, 'Expected application/json'],
  protocolVersion: [400, -32000, 'Invalid MCP protocol version'],
  size: [413, -32000, 'Request body too large'],
  frames: [413, -32000, 'Too many request body frames'],
  cancelled: [408, -32000, 'Request cancelled'],
  timeout: [408, -32000, 'Request body read timed out'],
  json: [400, -32700, 'Invalid JSON'],
  request: [400, -32600, 'Invalid request'],
  internal: [500, -32603, 'Internal error'],
} satisfies Record<string, readonly [number, number, string]>;

export function reject(reason: keyof typeof rejection, profile: Profile): Response {
  const [status, code, message] = rejection[reason];
  const body: JSONRPCErrorResponse = { jsonrpc: JSONRPC_VERSION, error: { code, message } };
  const headers = new Headers({ 'cache-control': 'no-store' });
  if (reason === 'method')
    headers.set('allow', profile === 'stateless' ? 'POST' : 'GET, POST, DELETE');
  return Response.json(body, { status, headers });
}

export type CheckedRequest =
  | Readonly<{ status: 'accepted'; request: Request; message?: unknown }>
  | Readonly<{ status: 'invalid_arguments'; name: string; id: string | number }>
  | Readonly<{ status: 'rejected'; response: Response }>;

type HeaderCheck =
  | Readonly<{ status: 'accepted'; version: string | null; request: Request }>
  | Readonly<{ status: 'rejected'; response: Response }>;

function validOrigin(value: string): boolean {
  if (value.length > 512) return false;
  try {
    const url = new URL(value);
    return (url.protocol === 'https:' || url.protocol === 'http:') && url.origin === value;
  } catch {
    return false;
  }
}

function acceptedMedia(value: string, expected: string): boolean {
  const [type, ...params] = value.split(';');
  return (
    type?.trim().toLowerCase() === expected &&
    params.length <= 1 &&
    params.every((param) => /^q=(?:1(?:\.0{0,3})?|0\.(?!0*$)[0-9]{1,3})$/i.test(param.trim()))
  );
}

function checkHeaders(request: Request, options: McpWorkerOptions, profile: Profile): HeaderCheck {
  const origins = options.allowedOrigins ?? [];
  if (origins.length > 64 || !origins.every(validOrigin)) {
    return { status: 'rejected', response: reject('internal', profile) };
  }
  const origin = request.headers.get('origin');
  if (origin !== null && !origins.includes(origin)) {
    return { status: 'rejected', response: reject('origin', profile) };
  }
  const version = request.headers.get('mcp-protocol-version');
  const post = request.method === 'POST';
  if (!post && !(profile === 'stateful' && ['GET', 'DELETE'].includes(request.method))) {
    return { status: 'rejected', response: reject('method', profile) };
  }
  if (version?.includes(',')) {
    return { status: 'rejected', response: reject('protocolVersion', profile) };
  }
  if (request.method === 'DELETE') return { status: 'accepted', version, request };
  const accept = request.headers.get('accept')?.split(',') ?? [];
  const accepts = (type: string): boolean => accept.some((value) => acceptedMedia(value, type));
  if (!accepts('text/event-stream') || (post && !accepts('application/json'))) {
    return { status: 'rejected', response: reject('accept', profile) };
  }
  if (!post) {
    // Normalize weighted or mixed-case values for the SDK's literal media check.
    const headers = new Headers(request.headers);
    headers.set('accept', 'text/event-stream');
    return { status: 'accepted', version, request: new Request(request, { headers }) };
  }
  const [type, ...params] = request.headers.get('content-type')?.split(';') ?? [];
  if (
    type?.trim().toLowerCase() !== 'application/json' ||
    !params.every((param) => /^charset=(?:utf-8|"utf-8")$/i.test(param.trim()))
  ) {
    return { status: 'rejected', response: reject('contentType', profile) };
  }
  return { status: 'accepted', version, request };
}

function inspectBody(
  bytes: Uint8Array,
  options: McpWorkerOptions,
  limit: number,
  profile: Profile,
  header: Extract<HeaderCheck, { status: 'accepted' }>,
): CheckedRequest {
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

  const message: unknown = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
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
  const headers = new Headers(header.request.headers);
  headers.set('content-type', 'application/json');
  headers.set('accept', 'application/json, text/event-stream');
  // The SDK receives the inspected message separately. Build its request
  // metadata without transferring or cloning the original body stream.
  const request = new Request(header.request.url, {
    method: header.request.method,
    headers,
    signal: header.request.signal,
  });
  return { status: 'accepted', request, message };
}

/** Run after host authentication, before passing a request to either Worker transport profile. */
export async function checkMcpRequest(
  request: Request,
  options: McpWorkerOptions,
  profile: Profile,
): Promise<CheckedRequest> {
  try {
    if (request.signal.aborted) {
      void request.body?.cancel().catch(() => undefined);
      return { status: 'rejected', response: reject('cancelled', profile) };
    }
    const header = checkHeaders(request, options, profile);
    if (header.status === 'rejected') return header;
    if (request.method !== 'POST') return { status: 'accepted', request: header.request };

    const limit = options.maxRequestBytes ?? options.guard.mcpDefaultRequestBytes();
    const timeout = options.bodyReadTimeoutMs ?? DEFAULT_BODY_READ_TIMEOUT_MS;
    if (
      !Number.isSafeInteger(limit) ||
      limit < 1 ||
      limit > options.guard.mcpMaximumRequestBytes() ||
      !Number.isSafeInteger(timeout) ||
      timeout < 1 ||
      timeout > MAXIMUM_BODY_READ_TIMEOUT_MS
    ) {
      return { status: 'rejected', response: reject('internal', profile) };
    }
    const bytes = new Uint8Array(limit);
    try {
      const body = await readBody(header.request.body, bytes, timeout, request.signal);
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

export function withoutCaching(response: Response): Response {
  const headers = new Headers(response.headers);
  headers.set('cache-control', 'no-store');
  return new Response(response.body, {
    status: response.status,
    statusText: response.statusText,
    headers,
  });
}

export function invalidArgumentsResponse(id: string | number, result?: CallToolResult): Response {
  const headers = { 'cache-control': 'no-store' };
  if (result !== undefined) {
    const validated = CallToolResultSchema.safeParse(result);
    if (!validated.success || validated.data.isError !== true) {
      return reject('internal', 'stateless');
    }
    const body: JSONRPCResultResponse = { jsonrpc: JSONRPC_VERSION, id, result: validated.data };
    return Response.json(body, { headers });
  }
  const body: JSONRPCErrorResponse = {
    jsonrpc: JSONRPC_VERSION,
    id,
    error: { code: -32602, message: 'Invalid parameters' },
  };
  return Response.json(body, { headers });
}
