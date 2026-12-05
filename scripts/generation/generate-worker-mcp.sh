#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
(
  cd "${repo_root}/apps/platform/contract"
  buf generate --disable-symlinks --template buf.gen.worker-mcp.yaml --output "${repo_root}" \
    --path proto/reallyme/platform/http/v1 --path proto/reallyme/platform/mcp/v1
)
pnpm --dir "${repo_root}/kits/app/worker-mcp" exec biome format --write src/generated
pnpm --dir "${repo_root}/kits/app/worker-mcp" exec tsc --project tsconfig.package.json
pnpm --dir "${repo_root}/kits/app/worker-mcp" exec biome format --write src/generated/package
