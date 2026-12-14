// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { Server } from '@modelcontextprotocol/sdk/server/index.js';
import { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js';
import { type McpEventStreamLimits, serveStatefulMcp } from '@reallyme/platform-worker-mcp';
import {
  initSync,
  inspectMcpRequest,
  mcpDefaultRequestBytes,
  mcpMaximumRequestBytes,
} from '../build/wasm/mcp_guard.js';

const guard = { inspectMcpRequest, mcpDefaultRequestBytes, mcpMaximumRequestBytes };
initSync({
  module: readFileSync(new URL('../build/wasm/mcp_guard_bg.wasm', import.meta.url)),
});

test('the same connected transport serves a legacy session until termination', async () => {
  const server = new Server({ name: 'fixture', version: '1' });
  const transport = new WebStandardStreamableHTTPServerTransport({
    sessionIdGenerator: () => crypto.randomUUID(),
    enableJsonResponse: true,
  });
  await server.connect(transport);
  async function send(
    method: string,
    session?: string,
    body?: Readonly<Record<string, unknown>>,
  ): Promise<Response> {
    const headers = new Headers({
      'content-type': 'application/json',
      accept: 'application/json, text/event-stream',
      'mcp-protocol-version': '2025-11-25',
    });
    if (session !== undefined) headers.set('mcp-session-id', session);
    const request = new Request('https://api.example/mcp', {
      method,
      headers,
      ...(body === undefined ? {} : { body: JSON.stringify(body) }),
    });
    return serveStatefulMcp(request, { transport }, { guard });
  }
  try {
    const initialized = await send('POST', undefined, {
      jsonrpc: '2.0',
      id: 1,
      method: 'initialize',
      params: {
        protocolVersion: '2025-11-25',
        capabilities: {},
        clientInfo: { name: 'fixture', version: '1' },
      },
    });
    assert.equal(initialized.status, 200);
    const session = initialized.headers.get('mcp-session-id');
    assert.notEqual(session, null);
    if (session === null) return;
    const notice = await send('POST', session, {
      jsonrpc: '2.0',
      method: 'notifications/initialized',
    });
    assert.equal(notice.status, 202);
    const ping = await send('POST', session, { jsonrpc: '2.0', id: 2, method: 'ping' });
    assert.equal(ping.status, 200);
    assert.deepEqual(await ping.json(), { jsonrpc: '2.0', id: 2, result: {} });
    const unknown = await send('POST', crypto.randomUUID(), {
      jsonrpc: '2.0',
      id: 3,
      method: 'ping',
    });
    assert.equal(unknown.status, 404);
    await verifyEventStream(transport, session);
    const terminated = await send('DELETE', session);
    assert.equal(terminated.status, 200);
    // A Worker host removes the connected transport from the session owner on
    // deletion. Subsequent lookups are rejected by that host's admission layer.
  } finally {
    await server.close();
  }
});

async function verifyEventStream(
  transport: WebStandardStreamableHTTPServerTransport,
  session: string,
): Promise<void> {
  const open = (
    accept = 'text/event-stream',
    streamLimits?: McpEventStreamLimits,
    signal?: AbortSignal,
  ): Promise<Response> =>
    serveStatefulMcp(
      new Request('https://api.example/mcp', {
        headers: { accept, 'mcp-protocol-version': '2025-11-25', 'mcp-session-id': session },
        ...(signal === undefined ? {} : { signal }),
      }),
      { transport, ...(streamLimits === undefined ? {} : { streamLimits }) },
      { guard },
    );

  for (const invalid of [
    'application/json',
    'text/event-stream;q=0',
    'text/event-stream;q=1;q=1',
    'text/event-stream-extra',
  ]) {
    const rejected = await open(invalid);
    assert.equal(rejected.status, 406);
    assert.equal(rejected.headers.get('cache-control'), 'no-store');
  }
  const limits = { lifetimeMs: 5000, idleMs: 5000, stallMs: 5000 };
  for (const invalid of [0, -1, 1.5, Number.NaN, 86_400_001]) {
    assert.equal((await open(undefined, { ...limits, lifetimeMs: invalid })).status, 500);
  }

  const client = new AbortController();
  const stream = await open('application/json, TEXT/EVENT-STREAM;Q=0.25', limits, client.signal);
  assert.equal(stream.status, 200);
  assert.equal(stream.headers.get('cache-control'), 'no-store');
  assert.equal(stream.headers.get('mcp-session-id'), session);
  assert.ok(stream.body);
  const pending = stream.body.getReader().read();
  client.abort('private reason');
  await assert.rejects(pending, { name: 'McpStreamError', code: 'cancelled' });

  // Each reconnect uses the same SDK session and requires its old slot to be free.
  for (const code of ['idle', 'lifetime', 'stall']) {
    const next = await open(undefined, { ...limits, [`${code}Ms`]: 20 });
    assert.equal(next.status, 200);
    assert.ok(next.body);
    const reader = next.body.getReader();
    const end = code === 'stall' ? reader.closed : reader.read();
    await assert.rejects(end, { name: 'McpStreamError', code });
    reader.releaseLock();
  }
  const connected = await open();
  assert.equal(connected.status, 200);
  await connected.body?.cancel();
  const reconnected = await open();
  assert.equal(reconnected.status, 200);
  await reconnected.body?.cancel();
}

test('a streamed initialization preserves the response event and reaches EOF', {
  timeout: 5000,
}, async () => {
  const server = new Server({ name: 'fixture', version: '1' });
  const transport = new WebStandardStreamableHTTPServerTransport({
    sessionIdGenerator: () => crypto.randomUUID(),
    enableJsonResponse: false,
  });
  await server.connect(transport);
  try {
    const request = new Request('https://api.example/mcp', {
      method: 'POST',
      headers: {
        'content-type': 'application/json',
        accept: 'application/json, text/event-stream',
        'mcp-protocol-version': '2025-11-25',
      },
      body: JSON.stringify({
        jsonrpc: '2.0',
        id: 31,
        method: 'initialize',
        params: {
          protocolVersion: '2025-11-25',
          capabilities: {},
          clientInfo: { name: 'fixture', version: '1' },
        },
      }),
    });
    const response = await serveStatefulMcp(request, { transport }, { guard });
    assert.equal(response.status, 200);
    assert.equal(response.headers.get('content-type'), 'text/event-stream');
    assert.equal(response.headers.get('cache-control'), 'no-store');
    const stream = await response.text();
    assert.match(stream, /^event: message$/m);
    assert.match(stream, /^data: .*"id":31/m);
    assert.match(stream, /"protocolVersion":"2025-11-25"/);
    assert.ok(stream.endsWith('\n\n'));
  } finally {
    await server.close();
  }
});
