#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${repo_root}"
scratch="$(mktemp -d)"
trap 'rm -rf -- "${scratch}"' EXIT

scripts/policy/verify-contract-boundaries.sh
python3 -B -m unittest discover -s scripts/generation -p 'test_*.py'
python3 -B -m unittest discover -s scripts/policy -p 'test_*.py'

readonly hsm_contract="apps/hsm-signing/contract"
contract_dirs=(apps/example/contract "${hsm_contract}" apps/platform/contract)
generated_dirs=(
  conformance/contracts/transport/src/generated
  apps/example/contract/src/generated
  "${hsm_contract}/src/generated"
  scripts/release/generated
  kits/app/src/generated
  kits/foundationdb/src/generated
  kits/typesense/src/generated
  kits/server/src/generated/native
  kits/postgres/src/generated/native
  kits/hsm/src/generated/native
  kits/hsm/connect/src/generated/native
  kits/mcp/src/generated/native
  workers/example/src/generated
  crates/platform/src/generated/native
  conformance/contracts/vendor/connectrpc/src/guarded/generated
  kits/nats/src/generated/native
  kits/valkey/src/generated/native
  kits/s3/src/generated/native
  kits/server/src/generated/documents
  servers/example/src/generated/documents
)
if [[ "$(git rev-parse --is-shallow-repository)" == true ]]; then
  printf 'contract checks require complete Git history\n' >&2
  exit 1
fi
release_sha=""
if release_tag="$(git describe --tags --match 'v[0-9]*' --abbrev=0 2>/dev/null)"; then
  release_sha="$(git rev-parse --verify "${release_tag}^{commit}")"
fi
base_sha="${CONTRACT_BASELINE_SHA:-}"
if [[ -z "${base_sha}" || "${base_sha}" == 0000000000000000000000000000000000000000 ]]; then
  # HEAD is the baseline for a repository's first commit. Lint and regenerate
  # it as usual, and compare every later commit with its change base.
  base_sha="$(git rev-parse --verify --quiet 'HEAD^1^{commit}' || git rev-parse --verify 'HEAD^{commit}')"
fi
if [[ ! "${base_sha}" =~ ^[0-9a-f]{40}$ ]] ||
  [[ "$(git rev-parse --verify "${base_sha}^{commit}")" != "${base_sha}" ]]; then
  printf 'contract baseline must be an available commit SHA\n' >&2
  exit 1
fi

baselines=("${base_sha}")
if [[ -n "${release_sha}" && "${base_sha}" != "${release_sha}" ]]; then
  baselines+=("${release_sha}")
fi

for contract in "${contract_dirs[@]}"; do
  buf lint "${contract}"
  for baseline in "${baselines[@]}"; do
    baseline_contract="${contract}"
    # Older Platform trees held the identical HSM protocol beneath the kit.
    if [[ "${contract}" == "${hsm_contract}" &&
      -z "$(git ls-tree -r --name-only "${baseline}" -- "${contract}/proto")" ]]; then
      baseline_contract="kits/hsm/contract"
    fi
    if [[ -z "$(git ls-tree -r --name-only "${baseline}" -- "${baseline_contract}/proto")" ]]; then
      printf '%s introduces schemas after %s\n' "${contract}" "${baseline}"
      continue
    fi
    # Compare against a known tree, even when a PR moves or deletes a file.
    baseline_dir="${scratch}/${baseline}/${baseline_contract}"
    mkdir -p "${baseline_dir}"
    git archive "${baseline}" -- "${baseline_contract}/buf.yaml" "${baseline_contract}/proto" |
      tar -xf - -C "${scratch}/${baseline}"
    buf breaking "${contract}" --against "${baseline_dir}"
  done
done

scripts/generation/generate-rust-contracts.sh
git diff --exit-code -- "${generated_dirs[@]}"
test -z "$(git ls-files --others --exclude-standard -- "${generated_dirs[@]}")"
cargo +1.100.1 check --locked \
  -p platform-transport-conformance -p reallyme-app-kit -p reallyme-example-contract -p reallyme-foundationdb-kit \
  -p reallyme-hsm-contract -p reallyme-hsm-connect \
  --features reallyme-app-kit/http-contract,reallyme-app-kit/mcp-contract,reallyme-example-contract/connect,reallyme-foundationdb-kit/tenant-admin
