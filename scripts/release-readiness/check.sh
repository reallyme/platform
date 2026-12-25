#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

set -euo pipefail

contracts_are_generated=false
if [[ "$#" -eq 1 && "$1" == --contracts-generated ]]; then
  contracts_are_generated=true
elif [[ "$#" -ne 0 ]]; then
  printf 'usage: %s [--contracts-generated]\n' "$0" >&2
  exit 2
fi

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${repo_root}"

# Use the checker's own lockfile for both the TypeScript API and descriptor reader.
# CI already prepared this checkout with npm ci and the isolated generators.
readonly readiness_revision=b6f97195f35f80786fd6277651aa273baee372b9
run_readiness() (
  if [[ "${GITHUB_ACTIONS:-}" == true ]]; then
    runner="$repo_root/.release-readiness"
  else
    runner="$(mktemp -d)"
    trap 'rm -rf -- "$runner"' EXIT
    git -C "$runner" init --quiet
    git -C "$runner" fetch --quiet --depth=1 https://github.com/reallyme/release-readiness.git "$readiness_revision"
    git -C "$runner" checkout --quiet --detach "$readiness_revision"
    npm ci --prefix "$runner" --ignore-scripts --no-audit --no-fund
  fi
  if [[ "$(git -C "$runner" rev-parse --verify HEAD)" != "$readiness_revision" ]]; then
    printf 'release-readiness checkout does not match the pinned revision\n' >&2
    exit 1
  fi
  git -C "$runner" diff --exit-code --quiet HEAD --
  # The mandatory TypeScript policy runs the complete Worker suite.
  RELEASE_READINESS_PUBLIC_REPO=true node "$runner/scripts/run-consumer-check.mjs"
)
run_readiness
cargo fmt --all -- --check
if [[ "${contracts_are_generated}" != true ]]; then
  scripts/conformance/verify-protobuf-contract.sh
fi
generated_status="$(git status --porcelain=v1 --untracked-files=all -- \
  apps/example/contract/src/generated kits/app/src/generated kits/foundationdb/src/generated \
  scripts/release/generated \
  kits/postgres/src/generated/native \
  kits/hsm/src/generated/native \
  kits/hsm/connect/src/generated/native \
  kits/mcp/src/generated/native \
  workers/example/src/generated \
  crates/platform/src/generated/native \
  conformance/contracts/vendor/connectrpc/src/guarded/generated \
  kits/nats/src/generated/native \
  kits/valkey/src/generated/native \
  kits/server/src/generated/native kits/s3/src/generated/native \
  kits/typesense/src/generated kits/server/src/generated/documents servers/example/src/generated/documents \
  apps/hsm-signing/contract/src/generated conformance/contracts/transport/src/generated)"
if [[ -n "${generated_status}" ]]; then
  printf '%s\n' "${generated_status}" >&2
  printf 'committed generated contract sources are stale; regenerate and commit the result\n' >&2
  exit 1
fi
scripts/policy/verify-contract-boundaries.sh
scripts/policy/verify-crypto-policy.sh
scripts/conformance/verify-example-app-feature-separation.sh
scripts/conformance/verify-server-kit-feature-separation.sh
scripts/policy/verify-workspace-standards.sh
node --test scripts/release/*.test.mjs
node scripts/release/publish_crates_in_order.mjs order
cargo check --locked -p reallyme-platform --no-default-features
cargo check --locked --workspace --all-features
cargo test --locked --workspace --all-features
cargo test --locked --workspace --all-features --doc
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings

if command -v cargo-deny >/dev/null 2>&1; then
  cargo deny check
else
  printf 'SKIP cargo deny check: cargo-deny is not installed\n' >&2
fi

if command -v cargo-audit >/dev/null 2>&1; then
  cargo audit
  cargo audit --file conformance/contracts/guarded-connect-codegen/Cargo.lock
  cargo audit --file conformance/contracts/vendor/connectrpc/Cargo.lock
else
  printf 'SKIP cargo audit: cargo-audit is not installed\n' >&2
fi

if command -v cargo-machete >/dev/null 2>&1; then
  cargo machete
else
  printf 'SKIP cargo machete: cargo-machete is not installed\n' >&2
fi
