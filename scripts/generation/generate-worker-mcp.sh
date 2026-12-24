#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
(
  cd "${repo_root}/apps/platform/contract"
  buf generate --disable-symlinks --template buf.gen.worker-mcp.yaml --output "${repo_root}" \
    --path proto/reallyme/platform/http/v1 --path proto/reallyme/platform/mcp/v1
  buf build --path proto/reallyme/platform/sdk/v1/mcp_sdk_wasm.proto --as-file-descriptor-set \
    --exclude-imports --exclude-source-info --disable-symlinks -o '-#format=json' |
    python3 -B "${repo_root}/scripts/generation/generate-worker.py"
)
# The isolated runner supplies an approved dependency tree without a
# package manager. Use the same local binaries in both environments.
cd "${repo_root}/kits/mcp/worker"
node_modules/.bin/biome format --write src/generated
node_modules/.bin/biome check --write src/generated/index.ts src/generated/worker_api.ts
node_modules/.bin/tsc --project tsconfig.package.json
node_modules/.bin/biome format --write src/generated/package
