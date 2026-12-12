// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import type { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js';
import {
  checkMcpRequest,
  invalidArgumentsResponse,
  type McpWorkerOptions,
  reject,
  withoutCaching,
} from './request_guard.ts';

/** An already admitted request and its host-owned session transport. */
export interface StatefulMcpSession {
  readonly transport: WebStandardStreamableHTTPServerTransport;
}

/**
 * Serve an opt-in legacy MCP session. The host authenticates every request
 * and resolves it to the same connected transport and owner, including GET
 * and DELETE. Keep the session pinned to its owner Durable Object or equivalent
 * host. The host is responsible for expiry, capacity, recovery and replay.
 *
 * The response stream belongs to the SDK and remains open after this call.
 */
export async function serveStatefulMcp(
  request: Request,
  session: StatefulMcpSession,
  options: McpWorkerOptions,
): Promise<Response> {
  const checked = await checkMcpRequest(request, options, 'stateful');
  if (checked.status === 'rejected') return checked.response;
  try {
    if (checked.status === 'invalid_arguments') {
      return invalidArgumentsResponse(checked.id);
    }
    return withoutCaching(
      await session.transport.handleRequest(checked.request, {
        parsedBody: checked.message,
      }),
    );
  } catch {
    return reject('internal', 'stateful');
  }
}
