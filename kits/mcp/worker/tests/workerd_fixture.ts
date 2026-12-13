// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import { Server } from '@modelcontextprotocol/sdk/server/index.js';
import { WebStandardStreamableHTTPServerTransport } from '@modelcontextprotocol/sdk/server/webStandardStreamableHttp.js';
import { serveStatefulMcp } from '@reallyme/platform-worker-mcp';
import {
  initSync,
  inspectMcpRequest,
  mcpDefaultRequestBytes,
  mcpMaximumRequestBytes,
} from '../build/wasm/mcp_guard.js';
import wasmModule from '../build/wasm/mcp_guard_bg.wasm';
import { serveFixture } from './fixture.ts';

const guard = { inspectMcpRequest, mcpDefaultRequestBytes, mcpMaximumRequestBytes };
initSync({ module: wasmModule });

interface Bindings {
  readonly SESSION: {
    readonly getByName: (name: string) => {
      readonly fetch: (request: Request) => Promise<Response>;
    };
  };
}

/** One transient transport per fixture owner. The test exercises the real object binding. */
export class McpSessionFixture {
  private connected?: Promise<WebStandardStreamableHTTPServerTransport>;

  async fetch(request: Request): Promise<Response> {
    const sessionId = request.headers.get('mcp-session-id');
    if (this.connected === undefined && sessionId !== null) {
      return new Response(null, { status: 404 });
    }

    this.connected ??= this.connect();
    return serveStatefulMcp(request, { transport: await this.connected }, { guard });
  }

  private async connect(): Promise<WebStandardStreamableHTTPServerTransport> {
    const server = new Server({ name: 'session-fixture', version: '1' });
    const transport = new WebStandardStreamableHTTPServerTransport({
      sessionIdGenerator: () => crypto.randomUUID(),
      enableJsonResponse: true,
      keepAliveMs: 25,
      onsessionclosed: () => {
        delete this.connected;
      },
    });
    await server.connect(transport);
    return transport;
  }
}

export default {
  async fetch(request: Request, env: Bindings): Promise<Response> {
    const path = new URL(request.url).pathname;
    if (path === '/session-mcp') {
      if (request.headers.get('authorization') !== 'Bearer conformance') {
        return new Response(null, { status: 401 });
      }
      return env.SESSION.getByName('conformance-owner').fetch(request);
    }
    if (path === '/stalled-mcp') {
      const stalled = new Request(request.url, {
        method: 'POST',
        headers: request.headers,
        body: new ReadableStream<Uint8Array>(),
      });
      return (await serveFixture(stalled, guard, 25)).response;
    }
    const { response, calls } = await serveFixture(request, guard);
    response.headers.set('x-fixture-calls', String(calls));
    return response;
  },
};
