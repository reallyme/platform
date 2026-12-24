// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/mcp_sdk_wasm.proto. Do not edit.

import type { Message } from '@bufbuild/protobuf';
import type { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js';
import type { CallToolResult, Tool } from '@modelcontextprotocol/sdk/types.js';
import type { z } from 'zod';
import type { WorkerRequestPolicy } from './reallyme/platform/mcp/v1/request_validation_pb.ts';

export interface McpWorkerGuard {
  readonly inspectMcpRequest: (
    bytes: Uint8Array,
    limit: number,
    stateful: boolean,
    version_header?: string,
  ) => number;
  readonly mcpDefaultRequestBytes: () => number;
  readonly mcpMaximumRequestBytes: () => number;
}
export const mcpResourceMetadataPath = '/.well-known/oauth-protected-resource/mcp';
export type Rejection =
  | 'unauthenticated'
  | 'insufficient_scope'
  | 'origin_rejected'
  | 'unavailable';

type Subject = string & z.$brand<'IntrospectedSubject'>;
export type Decision =
  | Readonly<{ status: 'granted'; subject: Subject }>
  | Readonly<{ status: Rejection }>;
export type McpOAuthTransport = (request: Request) => Promise<Response>;
type PolicyFields = Omit<WorkerRequestPolicy, keyof Message>;
export type McpWorkerOptions = Readonly<{ guard: McpWorkerGuard }> & {
  readonly [Field in keyof PolicyFields]?: PolicyFields[Field] extends (infer Item)[]
    ? readonly Item[]
    : Exclude<PolicyFields[Field], undefined>;
};
/** A connected transport owned by the authenticated session. */
export interface StatefulMcpSession {
  readonly transport: WebStandardStreamableHTTPServerTransport;
  readonly streamLimits?: McpEventStreamLimits;
}

export const maximumMs = 86400000;
export interface McpEventStreamLimits {
  /** Absolute response lifetime. */
  readonly lifetimeMs: number;
  /** Maximum wait while the reader has demand. */
  readonly idleMs: number;
  /** Maximum time without downstream demand. */
  readonly stallMs: number;
}
export const defaults: McpEventStreamLimits = Object.freeze({
  lifetimeMs: 600000,
  idleMs: 120000,
  stallMs: 30000,
});
export interface StatelessTools {
  readonly list: () => readonly Tool[];
  /** Pass the request signal to cancellable host operations. */
  readonly call: (
    name: string,
    argumentsValue: Readonly<Record<string, unknown>>,
    signal?: AbortSignal,
  ) => Promise<CallToolResult>;
  /** Map invalid arguments for a visible tool to an application failure. */
  readonly invalidArguments?: (name: string) => CallToolResult | undefined;
}
export interface McpOAuthGate {
  metadata(request: Request): Response;
  authorize(request: Request): Promise<Decision>;
  reject(status: Rejection): Response;
}
