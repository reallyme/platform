// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

import { z } from 'zod';
import { fetch as fetchRequest, initSync } from '../build/worker.js';
import wasmModule from '../build/worker_bg.wasm';

// Workers provides a precompiled module; no request data is retained at module scope.
initSync({ module: wasmModule });

const bindingsSchema = z.record(z.string(), z.unknown());

export default {
  async fetch(request: Request, bindings: unknown): Promise<Response> {
    const validated = bindingsSchema.safeParse(bindings);
    // Rust validates the individual bindings and returns the stable error envelope.
    return fetchRequest(request, validated.success ? validated.data : null);
  },
};
