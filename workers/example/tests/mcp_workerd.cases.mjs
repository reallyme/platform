// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
import { unstable_dev } from 'wrangler';
import { z } from 'zod';

const corpus = new URL('../../../kits/mcp/conformance/stateless.json', import.meta.url);
const cases = z.array(z.object({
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
})).parse(JSON.parse(readFileSync(corpus, 'utf-8')));

test('workerd runs the same MCP conformance cases as Server Kit', { timeout: 120_000 }, async () => {
  const dir = await mkdtemp(join(tmpdir(), 'platform-mcp-workerd-'));
  const config = join(dir, 'wrangler.json');
  const entrypoint = fileURLToPath(new URL(
    '../../../kits/mcp/worker/tests/workerd_fixture.ts', import.meta.url,
  ));
  await writeFile(config, JSON.stringify({
    name: 'platform-mcp-conformance',
    main: entrypoint,
    compatibility_date: '2026-12-02',
    compatibility_flags: ['nodejs_compat'],
    durable_objects: { bindings: [{ name: 'SESSION', class_name: 'McpSessionFixture' }] },
    migrations: [{ tag: 'v1', new_sqlite_classes: ['McpSessionFixture'] }],
  }));
  const usesFixtureLog = process.env.WRANGLER_LOG_PATH === undefined;
  process.env.WRANGLER_LOG_PATH ??= join(dir, 'wrangler.log');
  let worker;
  try {
    worker = await unstable_dev(entrypoint, {
      config,
      local: true,
      ip: '127.0.0.1',
      port: 0,
      inspectorPort: 0,
      persist: false,
      logLevel: 'error',
      experimental: { disableExperimentalWarning: true, watch: false },
    });
    for (const entry of cases) {
      const headers = new Headers({
        'content-type': entry.contentType ?? 'application/json',
        accept: entry.accept ?? 'application/json, text/event-stream',
        'mcp-protocol-version': entry.version ?? '2025-11-25',
      });
      if (!entry.unauthorized) headers.set('authorization', 'Bearer conformance');
      if (entry.origin !== undefined) headers.set('origin', entry.origin);
      const method = entry.method ?? 'POST';
      const body = entry.body ?? '';
      const response = await worker.fetch('/mcp', {
        method, headers,
        ...(method === 'POST' ? { body: body.padEnd(entry.padTo ?? body.length) } : {}),
      });
      assert.equal(response.status, entry.status, entry.name);
      assert.equal(response.headers.get('x-fixture-calls'), String(entry.calls ?? 0), entry.name);
      if (entry.unauthorized) {
        assert.equal(response.headers.get('www-authenticate'), 'Bearer', entry.name);
      } else {
        assert.equal(response.headers.get('cache-control'), 'no-store', entry.name);
      }
      if (entry.code !== undefined) {
        const reply = z.object({ error: z.object({ code: z.number() }) }).parse(await response.json());
        assert.equal(reply.error.code, entry.code, entry.name);
      } else if (entry.typed) {
        const reply = z.object({
          result: z.object({
            isError: z.literal(true),
            content: z.tuple([z.object({ text: z.literal('INVALID_IDENTITY_REQUEST') })]),
          }),
        });
        reply.parse(await response.json());
      } else {
        await response.body?.cancel();
      }
    }
    const stalled = await worker.fetch('/stalled-mcp', {
      headers: {
        authorization: 'Bearer conformance',
        'content-type': 'application/json',
        accept: 'application/json, text/event-stream',
      },
    });
    assert.equal(stalled.status, 408);
    await stalled.body?.cancel();
    await verifySession(worker);
  } finally {
    try {
      await worker?.stop();
    } finally {
      if (usesFixtureLog) delete process.env.WRANGLER_LOG_PATH;
      // Wrangler can finish a queued log write as the temporary tree is removed.
      await rm(dir, { recursive: true, force: true, maxRetries: 4, retryDelay: 50 });
    }
  }
});

async function verifySession(worker) {
  async function send(method, message, session, authorized = true) {
    const headers = new Headers({
      'content-type': 'application/json',
      accept: 'application/json, text/event-stream',
      'mcp-protocol-version': '2025-11-25',
    });
    if (authorized) headers.set('authorization', 'Bearer conformance');
    if (session !== undefined) headers.set('mcp-session-id', session);
    return worker.fetch('/session-mcp', {
      method, headers, ...(message === undefined ? {} : { body: JSON.stringify(message) }),
    });
  }

  const initialized = await send('POST', {
    jsonrpc: '2.0', method: 'initialize', id: 1,
    params: { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'fixture', version: '1' } },
  });
  assert.equal(initialized.status, 200);
  const session = z.string().min(1).parse(initialized.headers.get('mcp-session-id'));
  await initialized.body?.cancel();
  const notice = await send('POST', { jsonrpc: '2.0', method: 'notifications/initialized' }, session);
  assert.equal(notice.status, 202);
  const denied = await send('DELETE', undefined, session, false);
  assert.equal(denied.status, 401);
  const ping = { jsonrpc: '2.0', method: 'ping', id: 2 };
  const live = await send('POST', ping, session);
  assert.equal(live.status, 200);
  assert.deepEqual(await live.json(), { jsonrpc: '2.0', id: 2, result: {} });
  assert.equal((await send('GET', undefined, session, false)).status, 401);
  const events = await send('GET', undefined, session);
  assert.equal(events.status, 200);
  assert.equal(events.headers.get('content-type'), 'text/event-stream');
  assert.equal(events.headers.get('cache-control'), 'no-store');
  assert.equal(events.headers.get('mcp-session-id'), session);
  assert.ok(events.body);
  const reader = events.body.getReader();
  try {
    const first = await reader.read();
    assert.equal(first.done, false);
    assert.ok(first.value.byteLength > 0);
  } finally {
    await reader.cancel();
    reader.releaseLock();
  }
  assert.equal((await send('DELETE', undefined, session)).status, 200);
  assert.equal((await send('POST', ping, session)).status, 404);
  assert.equal((await send('GET', undefined, session)).status, 404);
}
