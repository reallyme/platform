// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0
const defaults = Object.freeze({
  lifetimeMs: 600_000,
  idleMs: 120_000,
  stallMs: 30_000,
});
const maximumMs = 86_400_000;
export function streamLimits(configured = defaults) {
  const { lifetimeMs, idleMs, stallMs } = configured;
  const valid = (ms) => Number.isSafeInteger(ms) && ms > 0 && ms <= maximumMs;
  return valid(lifetimeMs) && valid(idleMs) && valid(stallMs)
    ? { lifetimeMs, idleMs, stallMs }
    : undefined;
}
class McpStreamError extends Error {
  code;
  constructor(code) {
    super('MCP event stream ended');
    this.code = code;
    this.name = 'McpStreamError';
  }
}
/** Cancel only this exchange. The host may use the same session for a reconnect. */
export function guardEventStream(response, signal, limits) {
  const media = response.headers.get('content-type')?.split(';', 1)[0]?.trim().toLowerCase();
  if (media !== 'text/event-stream' || response.body === null) return response;
  const reader = response.body.getReader();
  let finished = false;
  let lifetime;
  let progress;
  let abort;
  function finish(cancel) {
    if (finished) return;
    finished = true;
    if (lifetime !== undefined) clearTimeout(lifetime);
    if (progress !== undefined) clearTimeout(progress);
    if (abort !== undefined) signal.removeEventListener('abort', abort);
    // Never forward caller-supplied reasons or wait for a stalled cancellation hook.
    if (cancel) void reader.cancel().catch(() => undefined);
    reader.releaseLock();
  }
  function fail(controller, code) {
    if (finished) return;
    finish(true);
    controller.error(new McpStreamError(code));
  }
  const body = new ReadableStream(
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
