// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { unstable_dev } from 'wrangler';
import { z } from 'zod';

const rpcPath = '/reallyme.example.v1.ExampleService/Hello';
const token = 'test-only-operational-probe-token-32';
const errorSchema = z.object({
  code: z.string(),
  message: z.string(),
  details: z.array(z.object({ type: z.string(), value: z.string() })).optional(),
});

async function startWorker(enabled, configured = true) {
  return unstable_dev('src/generated/fetch.ts', {
    config: 'wrangler.jsonc',
    local: true,
    ip: '127.0.0.1',
    port: 0,
    inspectorPort: 0,
    persist: false,
    logLevel: 'error',
    vars: {
      EXAMPLE_APP_CONFIG_JSONC: configured
        ? JSON.stringify({ public_base_url: "https://example.reallyme.net", hello_enabled: enabled, reflection_enabled: false, downstream: {}, example_custom_property: "test", cors: { allowed_origins: ['https://app.reallyme.net'] } })
        : 'invalid configuration',
      OPERATIONAL_PROBE_TOKEN: token,
    },
    experimental: { disableExperimentalWarning: true, watch: false },
  });
}

function assertSecurityHeaders(response) {
  assert.equal(response.headers.get('cache-control'), 'no-store');
  assert.equal(response.headers.get('x-content-type-options'), 'nosniff');
  assert.equal(response.headers.get('referrer-policy'), 'no-referrer');
  assert.match(response.headers.get('content-security-policy') ?? '', /default-src 'none'/);
}

test('Worker WebAssembly host preserves protobuf, HTTP and operational boundaries', { timeout: 120_000 }, async () => {
  const worker = await startWorker(true);
  try {
    const hello = await worker.fetch('/hello');
    assert.equal(hello.status, 200);
    assertSecurityHeaders(hello);
    assert.deepEqual(z.object({ message: z.string() }).parse(await hello.json()), {
      message: 'hello from example-app',
    });

    const connect = await worker.fetch(rpcPath, {
      method: 'POST', headers: { 'content-type': 'application/proto' }, body: new Uint8Array(),
    });
    assert.equal(connect.status, 200);
    assert.equal(connect.headers.get('content-type'), 'application/proto');
    const message = new TextEncoder().encode('hello from example-app');
    assert.deepEqual(new Uint8Array(await connect.arrayBuffer()), new Uint8Array([10, message.length, ...message]));

    for (const [body, headers, status, code] of [
      [new Uint8Array([10, 2, 255]), {}, 400, 'invalid_argument'],
      [new Uint8Array(), { 'connect-timeout-ms': '0' }, 504, 'deadline_exceeded'],
      [new Uint8Array(), { 'connect-timeout-ms': '1, 2' }, 400, 'invalid_argument'],
      [new Uint8Array(65_537), {}, 413, 'resource_exhausted'],
    ]) {
      const response = await worker.fetch(rpcPath, {
        method: 'POST', headers: { 'content-type': 'application/proto', ...headers }, body,
      });
      assert.equal(response.status, status);
      assertSecurityHeaders(response);
      assert.equal(errorSchema.parse(await response.json()).code, code);
    }

    const wrongType = await worker.fetch(rpcPath, {
      method: 'POST', headers: { 'content-type': 'application/json' }, body: '{}',
    });
    assert.equal(wrongType.status, 415);
    assert.equal(wrongType.headers.get('accept-post'), 'application/proto');

    for (const [path, authorization, status] of [
      ['/healthz', '', 403], ['/readyz', '', 403],
      ['/healthz', `Bearer ${token}`, 200], ['/readyz', `Bearer ${token}`, 200],
      ['/healthz', `Bearer ${token}, Bearer ${token}`, 403],
    ]) {
      const response = await worker.fetch(path, { headers: { authorization } });
      assert.equal(response.status, status);
      assertSecurityHeaders(response);
      await response.body?.cancel();
    }

    for (const [origin, expected] of [
      ['https://app.reallyme.net', 'https://app.reallyme.net'],
      ['https://app.reallyme.net.evil', null],
    ]) {
      const response = await worker.fetch('/hello', {
        method: 'OPTIONS',
        headers: { origin, 'access-control-request-method': 'GET' },
      });
      assert.equal(response.status, expected === null ? 405 : 204);
      assert.equal(response.headers.get('access-control-allow-origin'), expected);
      assertSecurityHeaders(response);
      await response.body?.cancel();
    }
  } finally {
    await worker.stop();
  }
});

test('disabled application retains schema-owned failure detail', { timeout: 120_000 }, async () => {
  const worker = await startWorker(false);
  try {
    const http = await worker.fetch('/hello');
    assert.equal(http.status, 403);
    const envelope = z.object({ error: errorSchema }).parse(await http.json());
    const connect = await worker.fetch(rpcPath, {
      method: 'POST', headers: { 'content-type': 'application/proto' }, body: new Uint8Array(),
    });
    assert.equal(connect.status, 403);
    const error = errorSchema.parse(await connect.json());
    assert.deepEqual(error.details, envelope.error.details);
    assert.equal(error.details?.[0]?.type, 'reallyme.example.v1.Failure');
    assert.equal(error.details?.[0]?.value, 'CAE=');
  } finally {
    await worker.stop();
  }
});

test('invalid configuration fails closed without disclosing binding contents', { timeout: 120_000 }, async () => {
  const worker = await startWorker(true, false);
  try {
    const response = await worker.fetch('/hello');
    assert.equal(response.status, 500);
    assertSecurityHeaders(response);
    const envelope = z.object({ error: errorSchema }).parse(await response.json());
    assert.equal(envelope.error.code, 'internal_server_error');
    assert.equal(envelope.error.message.includes('configuration'), false);
  } finally {
    await worker.stop();
  }
});
