#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
out_dir="${1:-${repo_root}/kits/mcp/worker/build/wasm}"
cd "${repo_root}"
if [[ "$(wasm-bindgen --version)" != 'wasm-bindgen 0.2.130' ]]; then
  printf 'wasm-bindgen-cli 0.2.130 is required\n' >&2
  exit 1
fi
source "${repo_root}/scripts/build/worker-rustflags.sh"
configure_worker_rustflags "${repo_root}"
cargo build --locked --release --target wasm32-unknown-unknown -p reallyme-mcp-kit \
  --no-default-features --features worker
target_dir="$(cargo metadata --locked --no-deps --format-version 1 |
  node -e 'const input = require("node:fs").readFileSync(0, "utf8"); process.stdout.write(JSON.parse(input).target_directory);')"
wasm-bindgen --target web --out-dir "${out_dir}" --out-name mcp_guard \
  "${target_dir}/wasm32-unknown-unknown/release/reallyme_mcp_kit.wasm"
