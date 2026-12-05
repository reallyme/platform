import { z } from 'zod';
declare const subject: z.core.$ZodBranded<z.ZodString, 'IntrospectedSubject', 'out'>;
type Subject = z.infer<typeof subject>;
type Rejection = 'unauthenticated' | 'insufficient_scope' | 'origin_rejected' | 'unavailable';
type Decision =
  | Readonly<{
      status: 'granted';
      subject: Subject;
    }>
  | Readonly<{
      status: Rejection;
    }>;
export declare const mcpResourceMetadataPath = '/.well-known/oauth-protected-resource/mcp';
export type McpOAuthTransport = (request: Request) => Promise<Response>;
export interface McpOAuthGate {
  metadata(request: Request): Response;
  authorize(request: Request): Promise<Decision>;
  reject(status: Rejection): Response;
}
/** Use the configured Authn issuer to authorize one independent MCP request. */
export declare function createMcpOAuth(
  input: unknown,
  scope: string,
  fetchIntrospection?: McpOAuthTransport,
): McpOAuthGate | undefined;
export {};
