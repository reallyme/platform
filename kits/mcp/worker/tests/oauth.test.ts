// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fromJsonString } from '@bufbuild/protobuf';
import { createMcpOAuth, mcpResourceMetadataPath } from '@reallyme/platform-worker-mcp';
import {
  HttpErrorCode,
  HttpErrorEnvelopeSchema,
} from '../src/generated/reallyme/platform/http/v1/http_pb.ts';
import { ProtectedResourceMetadataSchema } from '../src/generated/reallyme/platform/mcp/v1/oauth_pb.ts';

const config = {
  resource: 'https://api.example/mcp',
  issuer: 'https://auth.example',
  clientId: 'fixture_inspector',
  clientSecret: 'fixture_secret',
};
const scope = 'verifier.read';
const media = { 'content-type': 'application/json' };
const active =
  '{"active":true,"token_type":"Bearer","scope":"openid verifier.read","sub":"fixture-subject","aud":"https://api.example/mcp","exp":0}';

function request(headers: HeadersInit = { authorization: 'Bearer A+/=' }): Request {
  return new Request(config.resource, { method: 'POST', headers });
}

test('uses fixed Authn form introspection for an opaque bearer token', async () => {
  const gate = createMcpOAuth(config, scope, async (outgoing) => {
    assert.equal(outgoing.url, 'https://auth.example/introspect');
    assert.equal(outgoing.method, 'POST');
    assert.equal(outgoing.redirect, 'manual');
    const form = new URLSearchParams(await outgoing.text());
    assert.equal(form.get('client_id'), config.clientId);
    assert.equal(form.get('client_secret'), config.clientSecret);
    assert.equal(form.get('token_type_hint'), 'access_token');
    assert.equal(form.get('token'), 'A+/=');
    return new Response(active, { headers: media });
  });
  assert.ok(gate);
  assert.deepEqual(await gate.authorize(request()), {
    status: 'granted',
    subject: 'fixture-subject',
  });
});

test('checks audience forms, proof binding, scope, origin and response bounds', async () => {
  for (const [body, status] of [
    [
      active.replace('"aud":"https://api.example/mcp"', '"aud":["https://api.example/mcp"]'),
      'granted',
    ],
    [
      active.replace(
        '"aud":"https://api.example/mcp"',
        '"aud":["https://api.example/mcp","https://other.example/mcp"]',
      ),
      'unauthenticated',
    ],
    [active.replace('"exp":0', '"cnf":null'), 'unauthenticated'],
    [active.replace('"active":true', '"active":false'), 'unauthenticated'],
    [active.replace('verifier.read', 'verifier.reading'), 'insufficient_scope'],
    ['x'.repeat(8193), 'unavailable'],
  ]) {
    const gate = createMcpOAuth(config, scope, async () => new Response(body, { headers: media }));
    assert.ok(gate);
    assert.equal((await gate.authorize(request())).status, status);
  }
  let dispatched = false;
  const gate = createMcpOAuth(config, scope, async () => {
    dispatched = true;
    return new Response(null, { status: 302 });
  });
  assert.ok(gate);
  assert.equal(
    (await gate.authorize(request({ origin: 'https://other.example' }))).status,
    'origin_rejected',
  );
  assert.equal(
    (await gate.authorize(request({ authorization: 'Bearer A, Bearer B' }))).status,
    'unauthenticated',
  );
  assert.equal(dispatched, false);
  assert.equal((await gate.authorize(request())).status, 'unavailable');
  assert.equal(dispatched, true);
});

test('protects discovery and emits the generated Platform HTTP envelope', async () => {
  const gate = createMcpOAuth(config, scope);
  assert.ok(gate);
  const metadata = gate.metadata(new Request(new URL(mcpResourceMetadataPath, config.resource)));
  assert.equal(metadata.status, 200);
  assert.equal(metadata.headers.get('cache-control'), 'no-store');
  const value = fromJsonString(ProtectedResourceMetadataSchema, await metadata.text());
  assert.equal(value.resource, config.resource);
  assert.deepEqual(value.authorizationServers, [config.issuer]);
  assert.deepEqual(value.bearerMethodsSupported, ['header']);
  const denial = gate.reject('insufficient_scope');
  assert.equal(denial.status, 403);
  assert.match(denial.headers.get('www-authenticate') ?? '', /error="insufficient_scope"/u);
  const error = fromJsonString(HttpErrorEnvelopeSchema, await denial.text());
  assert.equal(error.error?.code, HttpErrorCode.forbidden);
});

test('rejects credentials above the native UTF-8 limit', () => {
  assert.ok(createMcpOAuth({ ...config, clientSecret: 'é'.repeat(256) }, scope));
  assert.equal(createMcpOAuth({ ...config, clientSecret: 'é'.repeat(257) }, scope), undefined);
});

test('abandons an introspection stream that supplies no bytes', async () => {
  let cancelled = false;
  const stream = new ReadableStream<Uint8Array>({
    pull(controller) {
      controller.enqueue(new Uint8Array());
    },
    async cancel() {
      cancelled = true;
      await new Promise<void>(() => {});
    },
  });
  const gate = createMcpOAuth(config, scope, async () => new Response(stream, { headers: media }));
  assert.ok(gate);
  assert.deepEqual(await gate.authorize(request()), { status: 'unavailable' });
  assert.equal(cancelled, true);
});

test('discards a late binding response even when cancellation stalls', async (context) => {
  const deadline = new AbortController();
  const timeout = context.mock.method(AbortSignal, 'timeout', () => deadline.signal);
  const exchange = Promise.withResolvers<Response>();
  const gate = createMcpOAuth(config, scope, () => exchange.promise);
  assert.ok(gate);
  const decision = gate.authorize(request());
  assert.equal(timeout.mock.callCount(), 1);
  assert.deepEqual(timeout.mock.calls[0]?.arguments, [4000]);
  deadline.abort();
  assert.deepEqual(await decision, { status: 'unavailable' });

  let cancelled = false;
  const stream = new ReadableStream<Uint8Array>({
    cancel() {
      cancelled = true;
      return new Promise<void>(() => {});
    },
  });
  exchange.resolve(new Response(stream, { headers: media }));
  await exchange.promise;
  assert.equal(cancelled, true);
});

test('bounds a stalled binding exchange and a stalled body', { timeout: 6500 }, async () => {
  const binding = createMcpOAuth(config, scope, async () => new Promise<Response>(() => {}));
  let cancelled = false;
  const stream = new ReadableStream<Uint8Array>({
    cancel() {
      cancelled = true;
    },
  });
  const body = createMcpOAuth(config, scope, async () => new Response(stream, { headers: media }));
  assert.ok(binding);
  assert.ok(body);
  assert.deepEqual(await Promise.all([binding.authorize(request()), body.authorize(request())]), [
    { status: 'unavailable' },
    { status: 'unavailable' },
  ]);
  assert.equal(cancelled, true);
});
