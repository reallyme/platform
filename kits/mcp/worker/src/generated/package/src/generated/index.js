// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0
import { createMcpOAuth as createMcpOAuthImpl } from '../../oauth.js';
import { serveStatefulMcp as serveStatefulMcpImpl } from '../../serve_stateful_mcp.js';
import { serveStatelessMcp as serveStatelessMcpImpl } from '../../serve_stateless_mcp.js';
export { mcpResourceMetadataPath } from './worker_api.js';
/** Serve one Streamable HTTP request after host admission. */
export const serveStatelessMcp = serveStatelessMcpImpl;
/** Serve a host-authenticated session pinned to its owner for its entire lifetime. */
export const serveStatefulMcp = serveStatefulMcpImpl;
/** Use the configured issuer to authorize one independent MCP request. */
export const createMcpOAuth = createMcpOAuthImpl;
