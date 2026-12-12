// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import { create, fromJsonString, toJsonString } from '@bufbuild/protobuf';
import { z } from 'zod';
import {
  HttpErrorCode,
  HttpErrorEnvelopeSchema,
} from './src/generated/reallyme/platform/http/v1/http_pb.ts';
import {
  ProtectedResourceMetadataSchema,
  type TokenIntrospection,
  TokenIntrospectionRequestSchema,
  TokenIntrospectionSchema,
} from './src/generated/reallyme/platform/mcp/v1/oauth_pb.ts';

const maximumTokenBytes = 4096;
const maximumResponseBytes = 8192;
const maximumClientSecretBytes = 512;
const maximumConsecutiveEmptyChunks = 64;
const introspectionTimeoutMs = 4000;
const slug = z.string().regex(/^[A-Za-z0-9._:-]{1,128}$/u);
const subject = z
  .string()
  .regex(/^[A-Za-z0-9._:-]{1,256}$/u)
  .brand<'IntrospectedSubject'>();
const configuration = z.strictObject({
  resource: z.string().max(512).pipe(z.url()),
  issuer: z.string().max(512).pipe(z.url()),
  clientId: slug,
  clientSecret: z.string().min(1).max(maximumClientSecretBytes),
});

type Subject = z.infer<typeof subject>;
type Rejection = 'unauthenticated' | 'insufficient_scope' | 'origin_rejected' | 'unavailable';
type Decision = Readonly<{ status: 'granted'; subject: Subject }> | Readonly<{ status: Rejection }>;

export const mcpResourceMetadataPath = '/.well-known/oauth-protected-resource/mcp';
export type McpOAuthTransport = (request: Request) => Promise<Response>;

export interface McpOAuthGate {
  metadata(request: Request): Response;
  authorize(request: Request): Promise<Decision>;
  reject(status: Rejection): Response;
}

function resourceUrl(raw: string, path: string): URL | undefined {
  const url = new URL(raw);
  if (
    url.protocol !== 'https:' ||
    url.search !== '' ||
    url.hash !== '' ||
    url.username !== '' ||
    url.password !== '' ||
    url.pathname !== path ||
    raw !== (path === '/' ? url.origin : url.href)
  )
    return undefined;
  return url;
}

function bearer(request: Request): string | undefined {
  const value = request.headers.get('authorization');
  if (value === null || value.length > maximumTokenBytes + 16) return undefined;
  const token = /^Bearer +([A-Za-z0-9._~+/\x2D]+=*)$/iu.exec(value)?.[1];
  return token !== undefined && token.length <= maximumTokenBytes ? token : undefined;
}

function discardBody(
  body: ReadableStream<Uint8Array> | ReadableStreamDefaultReader<Uint8Array> | null,
): void {
  // A service binding can supply its own stream. Its cancellation hook must
  // not extend the admission deadline once the response has been rejected.
  void body?.cancel().catch(() => undefined);
}

async function fetchBeforeDeadline(
  transport: McpOAuthTransport,
  request: Request,
): Promise<Response | undefined> {
  const signal = request.signal;
  if (signal.aborted) return undefined;
  const expired = Promise.withResolvers<undefined>();
  const expire = (): void => expired.resolve(undefined);
  signal.addEventListener('abort', expire, { once: true });
  try {
    return await Promise.race([
      expired.promise,
      transport(request).then((response) => {
        if (!signal.aborted) return response;
        discardBody(response.body);
        return undefined;
      }),
    ]);
  } finally {
    signal.removeEventListener('abort', expire);
  }
}

async function scopedResponse(
  response: Response,
  signal: AbortSignal,
): Promise<TokenIntrospection | undefined> {
  if (
    signal.aborted ||
    response.status !== 200 ||
    response.body === null ||
    response.headers.get('content-type')?.split(';')[0]?.trim().toLowerCase() !== 'application/json'
  ) {
    discardBody(response.body);
    return undefined;
  }
  const reader = response.body.getReader();
  const buffer = new Uint8Array(maximumResponseBytes);
  const abort = (): void => discardBody(reader);
  signal.addEventListener('abort', abort, { once: true });
  let offset = 0;
  let emptyChunks = 0;
  try {
    for (;;) {
      const part = await reader.read();
      if (part.done) break;
      try {
        emptyChunks = part.value.length === 0 ? emptyChunks + 1 : 0;
        if (
          signal.aborted ||
          emptyChunks > maximumConsecutiveEmptyChunks ||
          part.value.length > buffer.length - offset
        ) {
          abort();
          return undefined;
        }
        buffer.set(part.value, offset);
        offset += part.value.length;
      } finally {
        part.value.fill(0);
      }
    }
    if (signal.aborted) return undefined;
    return fromJsonString(
      TokenIntrospectionSchema,
      new TextDecoder('utf-8', { fatal: true }).decode(buffer.subarray(0, offset)),
      { ignoreUnknownFields: true },
    );
  } finally {
    signal.removeEventListener('abort', abort);
    buffer.fill(0);
    reader.releaseLock();
  }
}

function decide(message: Readonly<TokenIntrospection>, resource: string, scope: string): Decision {
  const { active, aud, cnf, tokenType } = message;
  const value = aud?.kind;
  const candidate =
    value?.case === 'listValue' && value.value.values.length === 1
      ? value.value.values[0]?.kind
      : value;
  if (
    active !== true ||
    cnf !== undefined ||
    tokenType?.toLowerCase() !== 'bearer' ||
    candidate?.case !== 'stringValue' ||
    candidate.value !== resource
  ) {
    return { status: 'unauthenticated' };
  }
  const scopes = message.scope;
  if (scopes === undefined || scopes.length > 1024 || !scopes.split(' ').includes(scope)) {
    return { status: 'insufficient_scope' };
  }
  const result = subject.safeParse(message.sub);
  return result.success
    ? { status: 'granted', subject: result.data }
    : { status: 'unauthenticated' };
}

function errorResponse(
  status: number,
  code: HttpErrorCode,
  message: string,
  headers: Headers,
): Response {
  const envelope = create(HttpErrorEnvelopeSchema, { error: { code, message } });
  return new Response(toJsonString(HttpErrorEnvelopeSchema, envelope), {
    status,
    headers,
  });
}

function responseHeaders(): Headers {
  return new Headers({
    'cache-control': 'no-store',
    'content-type': 'application/json',
  });
}

/** Use the configured Authn issuer to authorize one independent MCP request. */
export function createMcpOAuth(
  input: unknown,
  scope: string,
  fetchIntrospection: McpOAuthTransport = (request) => fetch(request),
): McpOAuthGate | undefined {
  const parsed = configuration.safeParse(input);
  if (!parsed.success || !slug.safeParse(scope).success) return undefined;
  const config = parsed.data;
  // Native admission bounds the form credential in UTF-8 bytes.
  const secret = new TextEncoder().encode(config.clientSecret);
  const secretSize = secret.length;
  secret.fill(0);
  if (secretSize > maximumClientSecretBytes) return undefined;
  const resource = resourceUrl(config.resource, '/mcp');
  const issuer = resourceUrl(config.issuer, '/');
  if (resource === undefined || issuer === undefined) return undefined;
  const resourceOrigin = resource.origin;
  const resourceHost = resource.host;
  const metadataUrl = new URL(mcpResourceMetadataPath, resource).href;
  const endpoint = new URL('/introspect', issuer);
  const discovery = create(ProtectedResourceMetadataSchema, {
    resource: config.resource,
    authorizationServers: [config.issuer],
    scopesSupported: [scope],
    bearerMethodsSupported: ['header'],
  });

  function validOrigin(request: Request): boolean {
    const origin = request.headers.get('origin');
    const host = request.headers.get('host')?.toLowerCase().replace(/:443$/u, '');
    return (
      new URL(request.url).origin === resourceOrigin &&
      (host === undefined || host === resourceHost) &&
      (origin === null || origin === resourceOrigin)
    );
  }

  function reject(status: Rejection): Response {
    const headers = responseHeaders();
    const challenge = `Bearer resource_metadata="${metadataUrl}", scope="${scope}"`;
    switch (status) {
      case 'unauthenticated':
        headers.set('www-authenticate', challenge);
        return errorResponse(401, HttpErrorCode.unauthorized, 'Unauthorized', headers);
      case 'insufficient_scope':
        headers.set('www-authenticate', `${challenge}, error="insufficient_scope"`);
        return errorResponse(403, HttpErrorCode.forbidden, 'Forbidden', headers);
      case 'origin_rejected':
        return errorResponse(403, HttpErrorCode.forbidden, 'Forbidden', headers);
      case 'unavailable':
        return errorResponse(
          503,
          HttpErrorCode.service_unavailable,
          'Service unavailable',
          headers,
        );
    }
  }

  return {
    metadata(request) {
      if (!validOrigin(request)) return reject('origin_rejected');
      const headers = responseHeaders();
      if (request.method !== 'GET') {
        headers.set('allow', 'GET');
        return errorResponse(405, HttpErrorCode.method_not_allowed, 'Method not allowed', headers);
      }
      return new Response(toJsonString(ProtectedResourceMetadataSchema, discovery), { headers });
    },
    async authorize(request) {
      if (!validOrigin(request)) return { status: 'origin_rejected' };
      const token = bearer(request);
      if (token === undefined) return { status: 'unauthenticated' };
      const message = create(TokenIntrospectionRequestSchema, {
        token,
        tokenTypeHint: 'access_token',
        clientId: config.clientId,
        clientSecret: config.clientSecret,
      });
      try {
        const request = new Request(endpoint, {
          method: 'POST',
          // Authn is the credential destination even when it returns a redirect.
          redirect: 'manual',
          signal: AbortSignal.timeout(introspectionTimeoutMs),
          headers: {
            'content-type': 'application/x-www-form-urlencoded',
            accept: 'application/json',
          },
          body: new URLSearchParams({
            token: message.token,
            token_type_hint: message.tokenTypeHint,
            client_id: message.clientId,
            client_secret: message.clientSecret,
          }),
        });
        const response = await fetchBeforeDeadline(fetchIntrospection, request);
        if (response === undefined) return { status: 'unavailable' };
        const result = await scopedResponse(response, request.signal);
        return result === undefined
          ? { status: 'unavailable' }
          : decide(result, config.resource, scope);
      } catch {
        return { status: 'unavailable' };
      }
    },
    reject,
  };
}
