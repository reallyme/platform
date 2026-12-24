// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/worker_sdk_fetch.proto. Do not edit.

import { z } from 'zod';
import { fetch as fetchRequest, initSync } from '../../build/worker.js';
import wasmModule from '../../build/worker_bg.wasm';

initSync({ module: wasmModule });

const bindingsSchema = z.record(z.string(), z.unknown());

export default {
  async fetch(request: Request, bindings: unknown): Promise<Response> {
    const validated = bindingsSchema.safeParse(bindings);
    // Rust validates individual bindings and returns the stable error envelope.
    return fetchRequest(request, validated.success ? validated.data : null);
  },
};
