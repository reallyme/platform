// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import { guardEventStream, streamLimits } from './event_stream.ts';
import {
  checkMcpRequest,
  invalidArgumentsResponse,
  reject,
  withoutCaching,
} from './request_guard.ts';
import type { McpWorkerOptions, StatefulMcpSession } from './src/generated/worker_api.ts';

/**
 * Serve an opt-in legacy MCP session. The host authenticates every request
 * and resolves it to the same connected transport and owner, including GET
 * and DELETE. Keep the session pinned to its owner Durable Object or equivalent
 * host. The host is responsible for expiry, capacity, recovery and replay.
 *
 * Aborting a request cancels its SSE reader. Configure SDK keepalives below
 * the idle limit and provide an event store when clients require replay.
 */
export async function serveStatefulMcp(
  request: Request,
  session: StatefulMcpSession,
  options: McpWorkerOptions,
): Promise<Response> {
  try {
    const limits = streamLimits(session.streamLimits);
    if (limits === undefined) return reject('internal', 'stateful');
    const checked = await checkMcpRequest(request, options, 'stateful');
    if (checked.status === 'rejected') return checked.response;
    if (request.signal.aborted) return reject('cancelled', 'stateful');
    if (checked.status === 'invalid_arguments') {
      return invalidArgumentsResponse(checked.id);
    }
    const response = await session.transport.handleRequest(checked.request, {
      parsedBody: checked.message,
    });
    return withoutCaching(guardEventStream(response, request.signal, limits));
  } catch {
    return reject('internal', 'stateful');
  }
}
