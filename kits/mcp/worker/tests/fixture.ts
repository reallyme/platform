// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import { type StatelessTools, serveStatelessMcp } from '@reallyme/platform-worker-mcp';
import type { McpWorkerGuard } from '../request_guard.ts';

export async function serveFixture(
  request: Request,
  guard: McpWorkerGuard,
  bodyReadTimeoutMs?: number,
): Promise<Readonly<{ response: Response; calls: number }>> {
  if (!request.headers.has('authorization')) {
    return {
      response: new Response(null, { status: 401, headers: { 'www-authenticate': 'Bearer' } }),
      calls: 0,
    };
  }
  let calls = 0;
  const tools: StatelessTools = {
    list: () => [
      {
        name: 'get_capabilities',
        inputSchema: {
          type: 'object',
          properties: { expectedContractSha256: { type: 'string' } },
          additionalProperties: false,
        },
      },
    ],
    async call() {
      calls += 1;
      return { content: [{ type: 'text', text: 'ok' }] };
    },
    invalidArguments: () => ({
      isError: true,
      content: [{ type: 'text', text: 'INVALID_IDENTITY_REQUEST' }],
    }),
  };
  const response = await serveStatelessMcp(request, { name: 'fixture', version: '1' }, tools, {
    guard,
    allowedOrigins: ['https://console.example'],
    ...(bodyReadTimeoutMs === undefined ? {} : { bodyReadTimeoutMs }),
  });
  return { response, calls };
}
