import { type CallToolResult } from '@modelcontextprotocol/sdk/types.js';
import type { McpWorkerOptions } from './src/generated/worker_api.ts';
export type Profile = 'stateless' | 'stateful';
declare const rejection: {
  origin: [number, number, string];
  method: [number, number, string];
  accept: [number, number, string];
  contentType: [number, number, string];
  protocolVersion: [number, number, string];
  size: [number, number, string];
  frames: [number, number, string];
  cancelled: [number, number, string];
  timeout: [number, number, string];
  json: [number, number, string];
  request: [number, number, string];
  internal: [number, number, string];
};
export declare function reject(reason: keyof typeof rejection, profile: Profile): Response;
type CheckedRequest =
  | Readonly<{
      status: 'accepted';
      request: Request;
      message?: unknown;
    }>
  | Readonly<{
      status: 'invalid_arguments';
      name: string;
      id: string | number;
    }>
  | Readonly<{
      status: 'rejected';
      response: Response;
    }>;
/** Run after host authentication, before passing a request to either Worker transport profile. */
export declare function checkMcpRequest(
  request: Request,
  options: McpWorkerOptions,
  profile: Profile,
): Promise<CheckedRequest>;
export declare function withoutCaching(response: Response): Response;
export declare function invalidArgumentsResponse(
  id: string | number,
  result?: CallToolResult,
): Response;
export {};
