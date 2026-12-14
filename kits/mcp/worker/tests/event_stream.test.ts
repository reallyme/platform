// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { guardEventStream } from '../event_stream.ts';

const limits = { lifetimeMs: 5000, idleMs: 5000, stallMs: 5000 };
const headers = { 'content-type': 'text/event-stream; charset=utf-8' };

test('cancellation releases a stalled SDK reader once without awaiting its cleanup', {
  timeout: 2000,
}, async () => {
  const client = new AbortController();
  let cancellations = 0;
  const source = new ReadableStream<Uint8Array>({
    cancel() {
      cancellations += 1;
      return new Promise<void>(() => {});
    },
  });
  const response = guardEventStream(new Response(source, { headers }), client.signal, limits);
  assert.ok(response.body);
  const reader = response.body.getReader();
  const pending = reader.read();
  await reader.cancel();
  client.abort();
  assert.equal((await pending).done, true);
  assert.equal(source.locked, false);
  assert.equal(cancellations, 1);
});

test('transport errors are classified without leaking the source failure', async () => {
  const source = new ReadableStream<Uint8Array>({
    pull(controller) {
      controller.error('private upstream diagnostic');
    },
  });
  const response = guardEventStream(
    new Response(source, { headers }),
    new AbortController().signal,
    limits,
  );
  await assert.rejects(response.text(), {
    name: 'McpStreamError',
    code: 'transport',
    message: 'MCP event stream ended',
  });
  assert.equal(source.locked, false);
});
