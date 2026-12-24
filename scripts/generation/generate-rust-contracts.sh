#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
readonly example_contract="apps/example/contract"
readonly hsm_contract="apps/hsm-signing/contract"
readonly transport_schema="proto/reallyme/conformance/v1"
readonly platform_contract="apps/platform/contract"
readonly app_schema="proto/reallyme/platform/app/v1"
readonly mcp_schema="proto/reallyme/platform/mcp/v1"
readonly http_schema="proto/reallyme/platform/http/v1"
readonly native_schema="proto/reallyme/platform/native/v1"
readonly documents_schema="proto/reallyme/platform/documents/v1"
readonly typesense_schema="proto/reallyme/platform/typesense/v1"
readonly sdk_schema="proto/reallyme/platform/sdk/v1"
readonly bindings_schema="proto/reallyme/platform/bindings/v1"
readonly storage_schema="proto/reallyme/platform/storage/v1"

readonly buffa_version=0.1.5
for plugin in protoc-gen-reallyme-buffa protoc-gen-reallyme-buffa-packaging; do
  if ! actual_version="$("${plugin}" --version)" ||
    [[ "${actual_version}" != "${plugin} ${buffa_version}" ]]; then
    printf 'contract generation requires %s %s\n' "${plugin}" "${buffa_version}" >&2
    exit 1
  fi
done

list_schema_inputs() {
  local contract="$1"
  shift
  # Build with the same module and path selection that generation uses.
  # Imported schemas, including Google's well-known types, are not ours to generate.
  (cd "${repo_root}/${contract}" &&
    buf build --as-file-descriptor-set --exclude-imports --disable-symlinks "$@" -o '-#format=json') |
    jq -r --arg prefix "${contract}/proto/" '.file[].name | $prefix + .'
}

scratch="$(mktemp -d)"
trap 'rm -rf -- "${scratch}"' EXIT
if [[ "${REALLYME_PROVENANCE_ISOLATED:-}" == 1 ]]; then
  # The runner stages every tracked schema without Git metadata. Inventory
  # the entire input tree so a newly added schema cannot escape generation.
  (cd "${repo_root}" && find . -name '*.proto' -print0) >"${scratch}/paths"
else
  git -C "${repo_root}" ls-files --cached --others --exclude-standard -z -- '*.proto' >"${scratch}/paths"
fi
while IFS= read -r -d '' schema; do
  schema="${schema#./}"
  # A deleted tracked file stays in the index until the change is staged.
  if [[ -e "${repo_root}/${schema}" || -L "${repo_root}/${schema}" ]]; then
    printf '%s\n' "${schema}"
  fi
done <"${scratch}/paths" | LC_ALL=C sort -u >"${scratch}/repository"
{
  list_schema_inputs "${example_contract}"
  list_schema_inputs "${platform_contract}" --path "${transport_schema}"
  list_schema_inputs "${hsm_contract}"
  list_schema_inputs "${platform_contract}" --path "${http_schema}"
  list_schema_inputs "${platform_contract}" --path "${app_schema}"
  list_schema_inputs "${platform_contract}" --path "${mcp_schema}"
  list_schema_inputs "${platform_contract}" --path "${native_schema}"
  list_schema_inputs "${platform_contract}" --path "${documents_schema}"
  list_schema_inputs "${platform_contract}" --path "${typesense_schema}"
  list_schema_inputs "${platform_contract}" --path "${sdk_schema}"
  list_schema_inputs "${platform_contract}" --path "${bindings_schema}"
  list_schema_inputs "${platform_contract}" --path "${storage_schema}"
} >"${scratch}/inputs"
LC_ALL=C sort -u "${scratch}/inputs" >"${scratch}/generation"
if ! diff -u "${scratch}/repository" "${scratch}/generation"; then
  printf 'every repository protobuf schema must have a Rust generation target\n' >&2
  exit 1
fi

readonly contract_dirs=(
  "${example_contract}"
)

for contract_dir in "${contract_dirs[@]}"; do
  if [[ ! -f "${repo_root}/${contract_dir}/buf.gen.yaml" ]]; then
    printf 'missing buf.gen.yaml for %s\n' "${contract_dir}" >&2
    exit 1
  fi

  generated_dir="${repo_root}/${contract_dir}/src/generated"
  # Contract output is reviewed source distributed with its contract crate.
  # Remove the exact output tree first so schema deletions cannot leave stale
  # modules behind; CI then verifies it matches the committed source.
  rm -rf "${generated_dir}"

  printf 'Generating Rust contract code for %s\n' "${contract_dir}"
  if [[ -f "${repo_root}/${contract_dir}/buf.gen.rust.yaml" ]]; then
    (cd "${repo_root}/${contract_dir}" && buf generate --disable-symlinks --template buf.gen.rust.yaml)
  else
    (cd "${repo_root}/${contract_dir}" && buf generate --disable-symlinks)
  fi

  if [[ ! -d "${generated_dir}" ]]; then
    printf 'missing generated directory for %s\n' "${contract_dir}" >&2
    exit 1
  fi

  (cd "${repo_root}/${contract_dir}" &&
    buf build --as-file-descriptor-set --exclude-imports --disable-symlinks -o '-#format=json') |
    python3 -B "${repo_root}/scripts/generation/generate-rpc-metadata.py" \
      --package-prefix EXAMPLE --output "${generated_dir}/rpc.rs"

  contract_parent="${repo_root}/${contract_dir%/contract}"
  license_stamper="${contract_parent}/scripts/stamp-generated-license-headers.py"
  if [[ -f "${license_stamper}" ]]; then
    python3 "${license_stamper}"
  fi

  # The generators emit valid Rust, but rustfmt still owns repository style.
  while IFS= read -r -d '' rust_file; do
    rustfmt --edition 2024 "${rust_file}"
  done < <(find "${generated_dir}" -name '*.rs' -print0)
done

generate_kit_bindings() {
  local schema="$1" template="$2" output="$3" module
  shift 3
  if [[ "$#" -eq 0 ]]; then
    set -- mod.rs
  fi
  rm -rf -- "${repo_root:?}/${output:?}"
  (cd "${repo_root}/${platform_contract}" && buf generate --disable-symlinks --path "${schema}" \
    --template "${template}" --output "${repo_root}")
  for module in "$@"; do
    if [[ ! -f "${repo_root}/${output}/${module}" ]]; then
      printf 'missing generated package for %s\n' "${schema}" >&2
      return 1
    fi
  done
  while IFS= read -r -d '' rust_file; do
    rustfmt --edition 2024 "${rust_file}"
  done < <(find "${repo_root}/${output}" -name '*.rs' -print0)
}

generate_kit_bindings "${http_schema}" buf.gen.http.yaml kits/app/src/generated
generate_kit_bindings "${app_schema}" buf.gen.app.yaml kits/app/src/generated/app
generate_kit_bindings "${mcp_schema}" buf.gen.mcp.yaml kits/app/src/generated/mcp
generate_kit_bindings "${storage_schema}" buf.gen.storage.yaml kits/foundationdb/src/generated

(cd "${repo_root}/${platform_contract}" &&
  buf build --path "${storage_schema}" --as-file-descriptor-set --exclude-imports \
    --exclude-source-info --disable-symlinks -o '-#format=json') |
  python3 -B "${repo_root}/scripts/generation/generate-storage.py"

# Generate constrained native signatures alongside the general wire bindings.
(cd "${repo_root}/${platform_contract}" &&
  buf build --path "${native_schema}" --path "${http_schema}" --path "${app_schema}" \
    --path "${documents_schema}" --path "${mcp_schema}" --as-file-descriptor-set \
    --exclude-imports --disable-symlinks -o '-#format=json') >"${scratch}/native.json"
(cd "${repo_root}/${example_contract}" &&
  buf build --as-file-descriptor-set --exclude-imports --exclude-source-info \
    --disable-symlinks -o '-#format=json') >"${scratch}/example.json"
python3 -B "${repo_root}/scripts/generation/generate-native.py" "${scratch}/native.json" "${scratch}/example.json"

# SDK options define the native call surface independently of wire DTOs.
(cd "${repo_root}/${platform_contract}" &&
  buf build --path "${sdk_schema}" --as-file-descriptor-set --exclude-imports \
    --exclude-source-info --disable-symlinks -o '-#format=json') |
  python3 -B "${repo_root}/scripts/generation/generate-sdk.py"

(cd "${repo_root}/${platform_contract}" &&
  buf build --path "${bindings_schema}" --as-file-descriptor-set --exclude-imports \
    --exclude-source-info --disable-symlinks -o '-#format=json') |
  python3 -B "${repo_root}/scripts/generation/generate-bindings.py"

# Deployment config keeps mandatory fields and bounded Rust domain types.
(cd "${repo_root}/${platform_contract}" &&
  buf build --path "${documents_schema}" --as-file-descriptor-set --exclude-imports \
    --exclude-source-info --disable-symlinks -o '-#format=json') |
  python3 -B "${repo_root}/scripts/generation/generate-documents.py"

# Numeric JSON and borrowed search arguments require a Typesense-specific projection.
(cd "${repo_root}/${platform_contract}" &&
  buf build --path "${typesense_schema}" --as-file-descriptor-set --exclude-imports \
    --disable-symlinks -o '-#format=json') |
  python3 -B "${repo_root}/scripts/generation/generate-typesense.py"

# Compile the transport service only into the private conformance crate.
readonly transport_output="conformance/contracts/transport/src/generated"
generate_kit_bindings "${transport_schema}" buf.gen.transport.yaml "${transport_output}" \
  buffa/mod.rs connect/mod.rs
(cd "${repo_root}/${platform_contract}" &&
  buf build --path "${transport_schema}" --as-file-descriptor-set --exclude-imports \
    --disable-symlinks -o '-#format=json') |
  python3 -B "${repo_root}/scripts/generation/generate-rpc-metadata.py" \
    --package-prefix CONFORMANCE --output "${repo_root}/${transport_output}/rpc.rs"
rustfmt --edition 2024 "${repo_root}/${transport_output}/rpc.rs"

# Isolated builds receive an independently pinned plugin on PATH. Normal
# builds must use the locked local crate even when another version is installed.
if [[ "${REALLYME_PROVENANCE_ISOLATED:-}" != 1 ]]; then
  guarded_plugin="$(cargo build --locked --message-format=json-render-diagnostics \
    --manifest-path "${repo_root}/conformance/contracts/guarded-connect-codegen/Cargo.toml" \
    --bin protoc-gen-guarded-connect |
    jq -ers '[.[] | select(.reason == "compiler-artifact" and .target.name == "protoc-gen-guarded-connect")
      | .executable | strings] | select(length == 1) | first')"
  if [[ ! -x "${guarded_plugin}" ]]; then
    printf 'missing guarded Connect generator\n' >&2
    exit 1
  fi
  # Keep unrelated Cargo build products out of the executable search path.
  ln -s "${guarded_plugin}" "${scratch}/protoc-gen-guarded-connect"
  export PATH="${scratch}:${PATH}"
fi

rm -rf -- "${repo_root:?}/${hsm_contract}/src/generated"
(cd "${repo_root}/${hsm_contract}" && buf generate --disable-symlinks)
while IFS= read -r -d '' rust_file; do
  rustfmt --edition 2024 "${rust_file}"
done < <(find "${repo_root}/${hsm_contract}/src/generated" -name '*.rs' -print0)
