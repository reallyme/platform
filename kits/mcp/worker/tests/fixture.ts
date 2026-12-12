// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import type { McpWorkerGuard } from '../request_guard.ts';
import { type StatelessTools, serveStatelessMcp } from '../serve_stateless_mcp.ts';

export async function serveFixture(
  request: Request,
  guard: McpWorkerGuard,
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
  });
  return { response, calls };
}
