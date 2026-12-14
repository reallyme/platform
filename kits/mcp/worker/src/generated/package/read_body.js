// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0
const MAX_BODY_FRAMES = 65_536;
export async function readBody(stream, bytes, timeoutMs, signal) {
  if (stream === null) return { status: 'read', length: 0 };
  const reader = stream.getReader();
  const deadline = { time: performance.now() + timeoutMs, expired: false };
  let timer;
  let finished = false;
  let abort;
  try {
    if (signal.aborted) return { status: 'cancelled' };
    const stop = new Promise((resolve) => {
      abort = () => {
        deadline.expired = true;
        resolve({ status: 'cancelled' });
      };
      signal.addEventListener('abort', abort, { once: true });
      timer = setTimeout(() => {
        // Mark the reader before returning so a pending read cannot write
        // after its buffer has been cleared by the caller.
        deadline.expired = true;
        resolve({ status: 'timeout' });
      }, timeoutMs);
    });
    const result = await Promise.race([readFrames(reader, bytes, deadline), stop]);
    if (signal.aborted) return { status: 'cancelled' };
    finished = result.status === 'read';
    return result;
  } finally {
    if (abort !== undefined) signal.removeEventListener('abort', abort);
    if (timer !== undefined) clearTimeout(timer);
    if (!finished) {
      // A stalled cancellation must not delay releasing the request slot.
      void reader.cancel().catch(() => undefined);
    }
    reader.releaseLock();
  }
}
async function readFrames(reader, bytes, deadline) {
  let length = 0;
  let frames = 0;
  try {
    for (;;) {
      const chunk = await reader.read();
      if (deadline.expired || performance.now() >= deadline.time) return { status: 'timeout' };
      if (chunk.done) return { status: 'read', length };
      // Ready empty frames can consume the scheduler without spending bytes.
      if (frames >= MAX_BODY_FRAMES) return { status: 'frames' };
      frames += 1;
      const data = chunk.value;
      if (!(data instanceof Uint8Array)) return { status: 'json' };
      if (data.byteLength > bytes.byteLength - length) return { status: 'size' };
      bytes.set(data, length);
      length += data.byteLength;
    }
  } catch {
    return { status: 'json' };
  }
}
