import {
  type CallToolResult,
  type Implementation,
  type Tool,
} from '@modelcontextprotocol/sdk/types.js';
import { type McpWorkerOptions } from './request_guard.ts';
export interface StatelessTools {
  readonly list: () => readonly Tool[];
  readonly call: (
    name: string,
    argumentsValue: Readonly<Record<string, unknown>>,
  ) => Promise<CallToolResult>;
  /** Map a visible tool's invalid arguments to its generated application failure. */
  readonly invalidArguments?: (name: string) => CallToolResult | undefined;
}
/** Serve one JSON-response Streamable HTTP request after host admission. */
export declare function serveStatelessMcp(
  request: Request,
  implementation: Implementation,
  tools: StatelessTools,
  options: McpWorkerOptions,
): Promise<Response>;
