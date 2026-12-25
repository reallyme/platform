#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
cd "${repo_root}"

if [[ "$(wasm-bindgen --version)" != 'wasm-bindgen 0.2.131' ]]; then
  printf 'wasm-bindgen-cli 0.2.131 is required\n' >&2
  exit 1
fi

source "${repo_root}/scripts/build/worker-rustflags.sh"
configure_worker_rustflags "${repo_root}"
cargo build --locked -p example-worker --target wasm32-unknown-unknown --release
target_dir="$(cargo metadata --locked --no-deps --format-version 1 |
  node -e 'let input=""; process.stdin.on("data", chunk => input += chunk); process.stdin.on("end", () => process.stdout.write(JSON.parse(input).target_directory));')"
wasm-bindgen --target web --out-dir workers/example/build --out-name worker \
  "${target_dir}/wasm32-unknown-unknown/release/example_worker.wasm"
