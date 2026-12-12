#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${repo_root}"
pnpm --dir workers/example install --frozen-lockfile
pnpm --dir workers/example worker:check
pnpm --dir workers/example typecheck
pnpm --dir workers/example lint
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner \
  cargo test --locked -p reallyme-app-kit --no-default-features --features worker-http \
  --target wasm32-unknown-unknown adapters::http::worker::tests
pnpm --dir kits/mcp/worker install --ignore-scripts --frozen-lockfile
pnpm --dir kits/mcp/worker test
pnpm --dir kits/mcp/worker typecheck
pnpm --dir kits/mcp/worker lint
pnpm --dir workers/example test
pnpm --dir workers/example test:mcp
