// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { Server } from '@modelcontextprotocol/sdk/server/index.js';
import { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js';
import { serveStatefulMcp } from '@reallyme/platform-worker-mcp';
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
    const terminated = await send('DELETE', session);
    assert.equal(terminated.status, 200);
    // A Worker host removes the connected transport from the session owner on
    // deletion. Subsequent lookups are rejected by that host's admission layer.
  } finally {
    await server.close();
  }
});
