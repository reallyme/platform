import type { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js';
import { type McpEventStreamLimits } from './event_stream.ts';
import { type McpWorkerOptions } from './request_guard.ts';
/** An already admitted request and its host-owned session transport. */
export interface StatefulMcpSession {
  readonly transport: WebStandardStreamableHTTPServerTransport;
  /** Limits for each SSE response, independent of the session lifetime. */
  readonly streamLimits?: McpEventStreamLimits;
}
/**
 * Serve an opt-in legacy MCP session. The host authenticates every request
 * and resolves it to the same connected transport and owner, including GET
 * and DELETE. Keep the session pinned to its owner Durable Object or equivalent
 * host. The host is responsible for expiry, capacity, recovery and replay.
 *
 * Aborting a request cancels its SSE reader. Configure SDK keepalives below
 * the idle limit and provide an event store when clients require replay.
 */
export declare function serveStatefulMcp(
  request: Request,
  session: StatefulMcpSession,
  options: McpWorkerOptions,
): Promise<Response>;
