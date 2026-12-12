// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import {
  JSONRPCErrorResponseSchema,
  JSONRPCResultResponseSchema,
} from '@modelcontextprotocol/sdk/types.js';
import { z } from 'zod';
import {
  initSync,
  inspectMcpRequest,
  mcpDefaultRequestBytes,
  mcpMaximumRequestBytes,
} from '../build/wasm/mcp_guard.js';
import { serveFixture } from './fixture.ts';

const guard = { inspectMcpRequest, mcpDefaultRequestBytes, mcpMaximumRequestBytes };
initSync({
  module: readFileSync(new URL('../build/wasm/mcp_guard_bg.wasm', import.meta.url)),
});
const corpusFile = new URL('../../../conformance/stateless.json', import.meta.url);
const cases = z
  .array(
    z.object({
      name: z.string(),
      status: z.number(),
      body: z.string().optional(),
      code: z.number().optional(),
      typed: z.boolean().optional(),
      calls: z.number().optional(),
      unauthorized: z.boolean().optional(),
      method: z.string().optional(),
      version: z.string().optional(),
      origin: z.string().optional(),
      contentType: z.string().optional(),
      accept: z.string().optional(),
      padTo: z.number().optional(),
    }),
  )
  .parse(JSON.parse(readFileSync(corpusFile, 'utf-8')));

for (const entry of cases) {
  test(entry.name, async () => {
    let reads = 0;
    const headers = new Headers({
      'content-type': entry.contentType ?? 'application/json',
      accept: entry.accept ?? 'application/json, text/event-stream',
      'mcp-protocol-version': entry.version ?? '2025-11-25',
    });
    if (!entry.unauthorized) headers.set('authorization', 'Bearer conformance');
    if (entry.origin !== undefined) headers.set('origin', entry.origin);
    const method = entry.method ?? 'POST';
    const payload = entry.body ?? '';
    const bytes = new TextEncoder().encode(payload.padEnd(entry.padTo ?? payload.length));
    const stream = new ReadableStream<Uint8Array>(
      {
        pull(controller) {
          if (reads * 256 >= bytes.length) {
            controller.close();
            return;
          }
          controller.enqueue(bytes.subarray(reads * 256, (reads + 1) * 256));
          reads += 1;
        },
      },
      { highWaterMark: 0 },
    );
    const init = {
      method,
      headers,
      ...(method === 'POST' ? { body: stream } : {}),
      duplex: 'half',
    };
    const request = new Request('https://api.example/mcp', init);
    const { response, calls } = await serveFixture(request, guard);
    assert.equal(response.status, entry.status);
    assert.equal(calls, entry.calls ?? 0);
    if (entry.unauthorized) {
      assert.equal(reads, 0);
      assert.equal(response.headers.get('www-authenticate'), 'Bearer');
    } else {
      assert.equal(response.headers.get('cache-control'), 'no-store');
    }
    if (response.status === 405) assert.equal(response.headers.get('allow'), 'POST');
    if (entry.status === 202) assert.equal(await response.text(), '');
    if (entry.code !== undefined) {
      const reply = JSONRPCErrorResponseSchema.parse(await response.json());
      assert.equal(reply.error.code, entry.code);
    }
    if (entry.typed) {
      const reply = JSONRPCResultResponseSchema.parse(await response.json());
      assert.equal(reply.id, 1);
      assert.equal(reply.result.isError, true);
      assert.deepEqual(reply.result.content, [{ type: 'text', text: 'INVALID_IDENTITY_REQUEST' }]);
    }
  });
}
