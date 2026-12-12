// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Proprietary
import { Server } from '@modelcontextprotocol/sdk/server/index.js';
import { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js';
import {
  CallToolRequestSchema,
  CallToolResultSchema,
  ErrorCode,
  ListToolsRequestSchema,
  McpError,
} from '@modelcontextprotocol/sdk/types.js';
import { CfWorkerJsonSchemaValidator } from '@modelcontextprotocol/sdk/validation/cfworker';
import {
  checkMcpRequest,
  invalidArgumentsResponse,
  reject,
  withoutCaching,
} from './request_guard.js';
const emptyArguments = Object.freeze(Object.create(null));
/** Serve one JSON-response Streamable HTTP request after host admission. */
export async function serveStatelessMcp(request, implementation, tools, options) {
  const checked = await checkMcpRequest(request, options, 'stateless');
  if (checked.status === 'rejected') return checked.response;
  try {
    const available = new Map();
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
function safeResult(result) {
  const validated = CallToolResultSchema.safeParse(result);
  if (!validated.success) throw new McpError(ErrorCode.InternalError, 'Internal error');
  return validated.data;
}
