#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

set -euo pipefail

# The protected launcher pins this script, all generation inputs and the
# external tool directory. Never resolve tools from a candidate checkout.
if [[ "${REALLYME_PROVENANCE_ISOLATED:-}" != 1 || "$#" != 1 || "$1" != /* ||
      ! "${HOME:-}" -ef . || ! "${TMPDIR:-}" -ef . || -e .git || -L .git ]]; then
  printf 'expected isolated generation root and absolute tool directory\n' >&2
  exit 2
fi
tools="$(cd -P -- "$1" && pwd)"
worker_modules="$PWD/kits/mcp/worker/node_modules"
if [[ "${tools}/" == "$PWD/"* || "${tools}" == *:* || -e "$worker_modules" || -L "$worker_modules" ]]; then
  printf 'isolated generation requires external dependencies\n' >&2
  exit 2
fi
export PATH="${tools}/bin:/usr/bin:/bin"
for tool in buf jq python3 rustfmt node protoc-gen-reallyme-buffa protoc-gen-reallyme-buffa-packaging \
  protoc-gen-connect-rust protoc-gen-guarded-connect; do
  if [[ ! -x "${tools}/bin/${tool}" ]]; then
    printf 'missing approved generation tool: %s\n' "$tool" >&2
    exit 1
  fi
done

# Keep compiler and platform caches separate from the byte-for-byte inventory.
cache="$(mktemp -d)"
trap 'rm -rf -- "$cache"' EXIT
export HOME="$cache" TMPDIR="$cache"
bash scripts/generation/generate-rust-contracts.sh
bash scripts/generation/import-connectrpc-source.sh --write "${tools}/connectrpc-0.9.1.crate"
ln -s "${tools}/node_modules" "$worker_modules"
trap 'unlink "$worker_modules"; rm -rf -- "$cache"' EXIT
bash scripts/generation/generate-worker-mcp.sh
