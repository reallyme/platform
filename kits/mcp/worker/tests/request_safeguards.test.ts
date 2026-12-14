// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import {
  ErrorCode,
  JSONRPCErrorResponseSchema,
  McpError,
} from '@modelcontextprotocol/sdk/types.js';
import {
  type McpWorkerOptions,
  type StatelessTools,
  serveStatelessMcp,
} from '@reallyme/platform-worker-mcp';
import {
  initSync,
  inspectMcpRequest,
  mcpDefaultRequestBytes,
  mcpMaximumRequestBytes,
} from '../build/wasm/mcp_guard.js';

const guard = { inspectMcpRequest, mcpDefaultRequestBytes, mcpMaximumRequestBytes };
initSync({ module: readFileSync(new URL('../build/wasm/mcp_guard_bg.wasm', import.meta.url)) });

const fixture = { name: 'fixture', version: '1' };
const noTools: StatelessTools = {
  list: () => [],
  call: async () => ({ content: [] }),
};

function post(body: string | ReadableStream<Uint8Array>, signal?: AbortSignal): Request {
  const init = {
    method: 'POST',
    headers: {
      'content-type': 'application/json',
      accept: 'application/json, text/event-stream',
    },
    body,
    duplex: 'half',
    ...(signal === undefined ? {} : { signal }),
  };
  return new Request('https://api.example/mcp', init);
}

async function assertReadFailure(
  stream: ReadableStream<Uint8Array>,
  options: McpWorkerOptions,
  status: number,
  message: string,
): Promise<void> {
  const response = await serveStatelessMcp(post(stream), fixture, noTools, options);
  assert.equal(response.status, status);
  assert.equal(response.headers.get('cache-control'), 'no-store');
  const envelope = JSONRPCErrorResponseSchema.parse(await response.json());
  assert.equal(envelope.error.message, message);
  assert.equal(stream.locked, false);
}

test('a stalled body releases its reader even when cancellation never settles', {
  timeout: 5_000,
}, async () => {
  let cancelled = false;
  const body = new ReadableStream<Uint8Array>({
    cancel() {
      cancelled = true;
      return new Promise<void>(() => {});
    },
  });
  await assertReadFailure(
    body,
    { guard, bodyReadTimeoutMs: 25 },
    408,
    'Request body read timed out',
  );
  assert.equal(cancelled, true);
});

test('empty frames exhaust the frame budget independently of the byte budget', {
  timeout: 5_000,
}, async () => {
  const body = new ReadableStream<Uint8Array>({
    pull(controller) {
      controller.enqueue(new Uint8Array());
    },
  });
  await assertReadFailure(
    body,
    { guard, bodyReadTimeoutMs: 60_000 },
    413,
    'Too many request body frames',
  );
});

test('a larger endpoint accepts its configured byte limit and refuses one byte more', async () => {
  const limit = 1_500_000;
  const options = { guard, maxRequestBytes: limit };
  const ping = JSON.stringify({ jsonrpc: '2.0', id: 7, method: 'ping' });
  const atLimit = await serveStatelessMcp(post(ping.padEnd(limit)), fixture, noTools, options);
  assert.equal(atLimit.status, 200);
  assert.deepEqual(await atLimit.json(), { jsonrpc: '2.0', id: 7, result: {} });

  const overLimit = await serveStatelessMcp(
    post(ping.padEnd(limit + 1)),
    fixture,
    noTools,
    options,
  );
  assert.equal(overLimit.status, 413);
  const envelope = JSONRPCErrorResponseSchema.parse(await overLimit.json());
  assert.equal(envelope.error.message, 'Request body too large');
});

test('invalid argument callback exceptions are reduced to a static internal error', async () => {
  const hidden = 'fixture-private-diagnostic';
  const tools: StatelessTools = {
    list: () => [
      {
        name: 'fixture',
        inputSchema: {
          type: 'object',
          properties: { digest: { type: 'string' } },
        },
      },
    ],
    call: async () => assert.fail('Invalid arguments must not reach the operation'),
    invalidArguments: () => {
      throw new McpError(ErrorCode.InvalidParams, hidden, { context: hidden });
    },
  };
  const request = post(
    JSON.stringify({
      jsonrpc: '2.0',
      id: 7,
      method: 'tools/call',
      params: { name: 'fixture', arguments: { digest: false } },
    }),
  );
  const response = await serveStatelessMcp(request, fixture, tools, { guard });
  const body = await response.text();
  assert.equal(body.includes(hidden), false);
  const envelope = JSONRPCErrorResponseSchema.parse(JSON.parse(body));
  assert.equal(envelope.id, 7);
  assert.equal(envelope.error.code, ErrorCode.InternalError);
  assert.equal(envelope.error.data, undefined);
});

test('aborting before or during a stalled upload releases the reader before dispatch', {
  timeout: 5000,
}, async () => {
  for (const before of [true, false]) {
    const client = new AbortController();
    let cancelled = 0;
    let catalogs = 0;
    const stream = new ReadableStream<Uint8Array>({
      cancel() {
        cancelled += 1;
        return new Promise<void>(() => {});
      },
    });
    const request = post(stream, client.signal);
    if (before) client.abort('private reason');
    const response = serveStatelessMcp(
      request,
      fixture,
      {
        ...noTools,
        list: () => {
          catalogs += 1;
          return [];
        },
      },
      { guard, bodyReadTimeoutMs: 60_000 },
    );
    if (!before) {
      assert.equal(stream.locked, true);
      client.abort('private reason');
    }
    const result = await response;
    assert.equal(result.status, 408);
    assert.equal(result.headers.get('cache-control'), 'no-store');
    const envelope = JSONRPCErrorResponseSchema.parse(await result.json());
    assert.equal(envelope.error.message, 'Request cancelled');
    assert.equal(cancelled, 1);
    assert.equal(stream.locked, false);
    assert.equal(catalogs, 0);
  }
});

test('a stateless tool can cancel host delivery when its caller disconnects', {
  timeout: 5000,
}, async () => {
  const client = new AbortController();
  const request = post(
    JSON.stringify({
      jsonrpc: '2.0',
      id: 8,
      method: 'tools/call',
      params: { name: 'deliver' },
    }),
    client.signal,
  );
  const started = Promise.withResolvers<void>();
  let stopped = false;
  const response = serveStatelessMcp(
    request,
    fixture,
    {
      list: () => [{ name: 'deliver', inputSchema: { type: 'object' } }],
      async call(_name, _args, signal) {
        assert.ok(signal);
        started.resolve();
        await new Promise<void>((resolve) =>
          signal.addEventListener('abort', () => resolve(), { once: true }),
        );
        stopped = true;
        return { content: [] };
      },
    },
    { guard },
  );
  await started.promise;
  client.abort('private reason');
  const result = await response;
  assert.equal(stopped, true);
  assert.equal((await result.text()).includes('private reason'), false);
});
