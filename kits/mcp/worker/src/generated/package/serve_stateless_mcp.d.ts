import { type Implementation } from '@modelcontextprotocol/sdk/types.js';
import type { McpWorkerOptions, StatelessTools } from './src/generated/worker_api.ts';
/** Serve one JSON-response Streamable HTTP request after host admission. */
export declare function serveStatelessMcp(
  request: Request,
  implementation: Implementation,
  tools: StatelessTools,
  options: McpWorkerOptions,
): Promise<Response>;
