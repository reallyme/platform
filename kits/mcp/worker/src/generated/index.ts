// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/mcp_sdk_wasm.proto. Do not edit.

import type { Implementation } from '@modelcontextprotocol/sdk/types.js';
import { createMcpOAuth as createMcpOAuthImpl } from '../../oauth.ts';
import { serveStatefulMcp as serveStatefulMcpImpl } from '../../serve_stateful_mcp.ts';
import { serveStatelessMcp as serveStatelessMcpImpl } from '../../serve_stateless_mcp.ts';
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
export const serveStatelessMcp: (
  request: Request,
  implementation: Implementation,
  tools: StatelessTools,
  options: McpWorkerOptions,
) => Promise<Response> = serveStatelessMcpImpl;
/** Serve a host-authenticated session pinned to its owner for its entire lifetime. */
export const serveStatefulMcp: (
  request: Request,
  session: StatefulMcpSession,
  options: McpWorkerOptions,
) => Promise<Response> = serveStatefulMcpImpl;
/** Use the configured issuer to authorize one independent MCP request. */
export const createMcpOAuth: (
  input: unknown,
  scope: string,
  fetchIntrospection?: McpOAuthTransport,
) => McpOAuthGate | undefined = createMcpOAuthImpl;
