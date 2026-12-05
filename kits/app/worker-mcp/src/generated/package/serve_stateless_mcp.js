// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Proprietary
import { Server } from '@modelcontextprotocol/sdk/server/index.js';
import { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js';
import {
  CallToolRequestSchema,
  ErrorCode,
  ListToolsRequestSchema,
  McpError,
} from '@modelcontextprotocol/sdk/types.js';
import { CfWorkerJsonSchemaValidator } from '@modelcontextprotocol/sdk/validation/cfworker';
const MAX_MCP_REQUEST_BYTES = 32 * 1024;
const emptyArguments = Object.freeze(Object.create(null));
/** Serve one JSON-response Streamable HTTP request using a host-authorized tool set. */
export async function serveStatelessMcp(request, implementation, tools) {
  if (request.method !== 'POST') {
    return new Response(null, { status: 405, headers: { allow: 'POST' } });
  }
  const validator = new CfWorkerJsonSchemaValidator();
  const available = new Map(tools.list().map((tool) => [tool.name, tool]));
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
    // The SDK validates the RPC envelope. The tool's declared JSON Schema
    // is the separate boundary for its argument values.
    const { properties, required, ...schema } = tool.inputSchema;
    const validate = validator.getValidator({
      ...schema,
      ...(properties === undefined ? {} : { properties }),
      ...(required === undefined ? {} : { required }),
    });
    if (!validate(argumentsValue).valid) {
      throw new McpError(ErrorCode.InvalidParams, 'Invalid tool arguments');
    }
    return tools.call(tool.name, argumentsValue);
  });
  // Each request has its own SDK context and reply. JSON mode finishes the
  // response before the handler closes the transient transport.
  const transport = new WebStandardStreamableHTTPServerTransport({
    enableJsonResponse: true,
    maxRequestBodySize: MAX_MCP_REQUEST_BYTES,
  });
  await server.connect(transport);
  try {
    return await transport.handleRequest(request);
  } finally {
    await server.close();
  }
}
