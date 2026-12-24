import type { Implementation } from '@modelcontextprotocol/sdk/types.js';
import type {
  McpOAuthGate,
  McpOAuthTransport,
  McpWorkerOptions,
  StatefulMcpSession,
  StatelessTools,
} from './worker_api.ts';
export type {
  McpEventStreamLimits,
  McpOAuthGate,
  McpOAuthTransport,
  McpWorkerGuard,
  McpWorkerOptions,
  StatefulMcpSession,
  StatelessTools,
} from './worker_api.ts';
export { mcpResourceMetadataPath } from './worker_api.ts';
/** Serve one Streamable HTTP request after host admission. */
export declare const serveStatelessMcp: (
  request: Request,
  implementation: Implementation,
  tools: StatelessTools,
  options: McpWorkerOptions,
) => Promise<Response>;
/** Serve a host-authenticated session pinned to its owner for its entire lifetime. */
export declare const serveStatefulMcp: (
  request: Request,
  session: StatefulMcpSession,
  options: McpWorkerOptions,
) => Promise<Response>;
/** Use the configured issuer to authorize one independent MCP request. */
export declare const createMcpOAuth: (
  input: unknown,
  scope: string,
  fetchIntrospection?: McpOAuthTransport,
) => McpOAuthGate | undefined;
