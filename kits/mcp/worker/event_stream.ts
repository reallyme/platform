// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

/** Positive whole milliseconds, each bounded to one day. */
export interface McpEventStreamLimits {
  /** Absolute response lifetime. Defaults to ten minutes. */
  readonly lifetimeMs: number;
  /** Maximum wait for bytes while the reader has demand. Defaults to two minutes. */
  readonly idleMs: number;
  /** Maximum time without downstream demand. Defaults to thirty seconds. */
  readonly stallMs: number;
}

const defaults: McpEventStreamLimits = Object.freeze({
  lifetimeMs: 600_000,
  idleMs: 120_000,
  stallMs: 30_000,
});
const maximumMs = 86_400_000;

export function streamLimits(
  configured: McpEventStreamLimits = defaults,
): McpEventStreamLimits | undefined {
  const { lifetimeMs, idleMs, stallMs } = configured;
  const valid = (ms: number): boolean => Number.isSafeInteger(ms) && ms > 0 && ms <= maximumMs;
  return valid(lifetimeMs) && valid(idleMs) && valid(stallMs)
    ? { lifetimeMs, idleMs, stallMs }
    : undefined;
}

type StreamFailure = 'cancelled' | 'lifetime' | 'idle' | 'stall' | 'transport';

class McpStreamError extends Error {
  constructor(readonly code: StreamFailure) {
    super('MCP event stream ended');
    this.name = 'McpStreamError';
  }
}

/** Cancel only this exchange. The host may use the same session for a reconnect. */
export function guardEventStream(
  response: Response,
  signal: AbortSignal,
  limits: McpEventStreamLimits,
): Response {
  const media = response.headers.get('content-type')?.split(';', 1)[0]?.trim().toLowerCase();
  if (media !== 'text/event-stream' || response.body === null) return response;

  const reader = response.body.getReader();
  let finished = false;
  let lifetime: ReturnType<typeof setTimeout> | undefined;
  let progress: ReturnType<typeof setTimeout> | undefined;
  let abort: (() => void) | undefined;

  function finish(cancel: boolean): void {
    if (finished) return;
    finished = true;
    if (lifetime !== undefined) clearTimeout(lifetime);
    if (progress !== undefined) clearTimeout(progress);
    if (abort !== undefined) signal.removeEventListener('abort', abort);
    // Never forward caller-supplied reasons or wait for a stalled cancellation hook.
    if (cancel) void reader.cancel().catch(() => undefined);
    reader.releaseLock();
  }

  function fail(
    controller: ReadableStreamDefaultController<Uint8Array>,
    code: StreamFailure,
  ): void {
    if (finished) return;
    finish(true);
    controller.error(new McpStreamError(code));
  }

  const body = new ReadableStream<Uint8Array>(
    {
      start(controller) {
        abort = () => fail(controller, 'cancelled');
        if (signal.aborted) return abort();
        signal.addEventListener('abort', abort, { once: true });
        lifetime = setTimeout(() => fail(controller, 'lifetime'), limits.lifetimeMs);
        progress = setTimeout(() => fail(controller, 'stall'), limits.stallMs);
      },
      async pull(controller) {
        if (finished) return;
        if (progress !== undefined) clearTimeout(progress);
        progress = setTimeout(() => fail(controller, 'idle'), limits.idleMs);
        try {
          const frame = await reader.read();
          // Cancellation can settle a pending read after its controller was closed.
          if (finished) return;
          if (frame.done) {
            finish(false);
            controller.close();
            return;
          }
          controller.enqueue(frame.value);
          clearTimeout(progress);
          progress = setTimeout(() => fail(controller, 'stall'), limits.stallMs);
        } catch {
          fail(controller, 'transport');
        }
      },
      cancel() {
        finish(true);
      },
    },
    {
      // A queued read must represent real client demand, even before the first event.
      highWaterMark: 0,
    },
  );
  return new Response(body, response);
}
