// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Proprietary

import { Server } from '@modelcontextprotocol/sdk/server/index.js';
import { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js';
import {
  CallToolRequestSchema,
  type CallToolResult,
  CallToolResultSchema,
  ErrorCode,
  type Implementation,
  ListToolsRequestSchema,
  McpError,
  type Tool,
} from '@modelcontextprotocol/sdk/types.js';
import { CfWorkerJsonSchemaValidator } from '@modelcontextprotocol/sdk/validation/cfworker';
import {
  checkMcpRequest,
  invalidArgumentsResponse,
  type McpWorkerOptions,
  reject,
  withoutCaching,
} from './request_guard.ts';

const emptyArguments: Readonly<Record<string, unknown>> = Object.freeze(Object.create(null));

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
export async function serveStatelessMcp(
  request: Request,
  implementation: Implementation,
  tools: StatelessTools,
  options: McpWorkerOptions,
): Promise<Response> {
  const checked = await checkMcpRequest(request, options, 'stateless');
  if (checked.status === 'rejected') return checked.response;
  try {
    const available = new Map<string, Tool>();
    for (const tool of tools.list()) {
      if (available.has(tool.name)) return reject('internal', 'stateless');
      available.set(tool.name, tool);
    }
    if (checked.status === 'invalid_arguments') {
      const result = available.has(checked.name)
        ? tools.invalidArguments?.(checked.name)
        : undefined;
      return invalidArgumentsResponse(checked.id, result);
    }

    const validator = new CfWorkerJsonSchemaValidator();
    const server = new Server(implementation, {
      capabilities: { tools: {} },
      jsonSchemaValidator: validator,
    });
    server.setRequestHandler(ListToolsRequestSchema, async ({ params }) => {
      if (params?.cursor !== undefined) {
        throw new McpError(ErrorCode.InvalidParams, 'Invalid tool list cursor');
      }
      return { tools: [...available.values()] };
    });
    server.setRequestHandler(CallToolRequestSchema, async ({ params }) => {
      const tool = available.get(params.name);
      if (tool === undefined) {
        throw new McpError(ErrorCode.InvalidParams, 'Unknown tool');
      }
      const argumentsValue = params.arguments ?? emptyArguments;
      // The catalog schema describes the app's generated wire message. The
      // transport envelope alone cannot validate values for that operation.
      const { properties, required, ...schema } = tool.inputSchema;
      const validate = validator.getValidator({
        ...schema,
        ...(properties === undefined ? {} : { properties }),
        ...(required === undefined ? {} : { required }),
      });
      if (!validate(argumentsValue).valid) {
        const result = tools.invalidArguments?.(tool.name);
        if (result !== undefined && result.isError === true) return safeResult(result);
        throw new McpError(ErrorCode.InvalidParams, 'Invalid parameters');
      }
      try {
        return safeResult(await tools.call(tool.name, argumentsValue));
      } catch {
        // Hosts return generated domain failures as tool results. Exceptions
        // may contain downstream response data and must not reach the client.
        throw new McpError(ErrorCode.InternalError, 'Internal error');
      }
    });

    const transport = new WebStandardStreamableHTTPServerTransport({
      enableJsonResponse: true,
      maxRequestBodySize: options.maxRequestBytes ?? options.guard.mcpDefaultRequestBytes(),
    });
    try {
      await server.connect(transport);
      return withoutCaching(
        await transport.handleRequest(checked.request, { parsedBody: checked.message }),
      );
    } finally {
      await server.close();
    }
  } catch {
    return reject('internal', 'stateless');
  }
}

function safeResult(result: CallToolResult): CallToolResult {
  const validated = CallToolResultSchema.safeParse(result);
  if (!validated.success) throw new McpError(ErrorCode.InternalError, 'Internal error');
  return validated.data;
}
