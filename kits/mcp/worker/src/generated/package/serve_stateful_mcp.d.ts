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
export declare function serveStatefulMcp(
  request: Request,
  session: StatefulMcpSession,
  options: McpWorkerOptions,
): Promise<Response>;
