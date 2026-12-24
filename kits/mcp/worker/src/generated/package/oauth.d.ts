import { type McpOAuthGate, type McpOAuthTransport } from './src/generated/worker_api.ts';
/** Use the configured Authn issuer to authorize one independent MCP request. */
export declare function createMcpOAuth(
  input: unknown,
  scope: string,
  fetchIntrospection?: McpOAuthTransport,
): McpOAuthGate | undefined;
