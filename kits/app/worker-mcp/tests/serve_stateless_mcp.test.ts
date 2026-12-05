// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  ErrorCode,
  JSONRPCErrorResponseSchema,
  JSONRPCResultResponseSchema,
  LATEST_PROTOCOL_VERSION,
} from '@modelcontextprotocol/sdk/types.js';
import { type StatelessTools, serveStatelessMcp } from '../serve_stateless_mcp.ts';

test('dispatches only advertised tools whose arguments satisfy their schema', async () => {
  const calls: string[] = [];
  const tools: StatelessTools = {
    list: () => [
      {
        name: 'fixture',
        inputSchema: {
          type: 'object',
          properties: { key: { type: 'string' } },
          required: ['key'],
          additionalProperties: false,
        },
      },
    ],
    async call(name, values) {
      calls.push(name);
      return { content: [{ type: 'text', text: String(values.key) }] };
    },
  };
  async function dispatch(name: string, args: Readonly<Record<string, unknown>>): Promise<unknown> {
    // This fixture goes through the SDK's actual HTTP and JSON-RPC boundary.
    const body = JSON.stringify({
      jsonrpc: '2.0',
      id: 1,
      method: 'tools/call',
      params: { name, arguments: args },
    });
    const response = await serveStatelessMcp(
      new Request('https://api.example/mcp', {
        method: 'POST',
        headers: {
          'content-type': 'application/json',
          accept: 'application/json, text/event-stream',
          'mcp-protocol-version': LATEST_PROTOCOL_VERSION,
        },
        body,
      }),
      { name: 'fixture', version: '1.0.0' },
      tools,
    );
    return response.json();
  }

  for (const [name, args] of [
    ['other', { key: 'value' }],
    ['fixture', { key: 1 }],
    ['fixture', { key: 'value', other: 'extra' }],
  ] as const) {
    const error = JSONRPCErrorResponseSchema.parse(await dispatch(name, args));
    assert.equal(error.error.code, ErrorCode.InvalidParams);
  }
  assert.deepEqual(calls, []);
  const result = JSONRPCResultResponseSchema.parse(await dispatch('fixture', { key: 'value' }));
  assert.ok(result.result);
  assert.deepEqual(calls, ['fixture']);
});
