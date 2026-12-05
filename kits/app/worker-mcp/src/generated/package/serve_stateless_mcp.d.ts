import {
  type CallToolResult,
  type Implementation,
  type Tool,
} from '@modelcontextprotocol/sdk/types.js';
export interface StatelessTools {
  readonly list: () => readonly Tool[];
  readonly call: (
    name: string,
    argumentsValue: Readonly<Record<string, unknown>>,
  ) => Promise<CallToolResult>;
}
/** Serve one JSON-response Streamable HTTP request using a host-authorized tool set. */
export declare function serveStatelessMcp(
  request: Request,
  implementation: Implementation,
  tools: StatelessTools,
): Promise<Response>;
