// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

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
  /** Pass the request signal to cancellable host operations such as outbound delivery. */
  readonly call: (
    name: string,
    argumentsValue: Readonly<Record<string, unknown>>,
    signal?: AbortSignal,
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
    if (request.signal.aborted) return reject('cancelled', 'stateless');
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
      const result = await callTool(validator, tools, tool, argumentsValue, request.signal);
      if (result === undefined) {
        throw new McpError(ErrorCode.InvalidParams, 'Invalid parameters');
      }
      return result;
    });

    const transport = new WebStandardStreamableHTTPServerTransport({
      enableJsonResponse: true,
      maxRequestBodySize: options.maxRequestBytes ?? options.guard.mcpDefaultRequestBytes(),
    });
    try {
      await server.connect(transport);
      if (request.signal.aborted) return reject('cancelled', 'stateless');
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

async function callTool(
  validator: CfWorkerJsonSchemaValidator,
  tools: StatelessTools,
  tool: Tool,
  argumentsValue: Readonly<Record<string, unknown>>,
  signal: AbortSignal,
): Promise<CallToolResult | undefined> {
  try {
    // The catalog schema describes the application's generated wire message.
    const { properties, required, ...schema } = tool.inputSchema;
    const validate = validator.getValidator({
      ...schema,
      ...(properties === undefined ? {} : { properties }),
      ...(required === undefined ? {} : { required }),
    });
    if (validate(argumentsValue).valid) {
      if (signal.aborted) throw new McpError(ErrorCode.InternalError, 'Request cancelled');
      return safeResult(await tools.call(tool.name, argumentsValue, signal));
    }
    const result = tools.invalidArguments?.(tool.name);
    if (result !== undefined && result.isError === true) return safeResult(result);
    return undefined;
  } catch {
    // The SDK serializes exceptions from the handler. The callback and
    // validator may throw with application data in their message or details.
    throw new McpError(ErrorCode.InternalError, 'Internal error');
  }
}

function safeResult(result: CallToolResult): CallToolResult {
  const validated = CallToolResultSchema.safeParse(result);
  if (!validated.success) throw new McpError(ErrorCode.InternalError, 'Internal error');
  return validated.data;
}
