# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

configure_worker_rustflags() {
  local source_root="$1"
  local cargo_root="${CARGO_HOME:-${HOME}/.cargo}"
  local sysroot
  sysroot="$("${RUSTC:-rustc}" --print sysroot)"
  if [[ -d "${cargo_root}" ]]; then
    cargo_root="$(cd "${cargo_root}" && pwd -P)"
  fi

  # Preserve explicit caller flags. The encoded form keeps paths with spaces
  # in one argument and takes precedence over Cargo's plain RUSTFLAGS.
  local separator=$'\x1f'
  local flags="${CARGO_ENCODED_RUSTFLAGS-}"
  local -a caller_flags=()
  if [[ -z "${CARGO_ENCODED_RUSTFLAGS+x}" && -n "${RUSTFLAGS-}" ]]; then
    IFS=$' \t\r' read -r -a caller_flags <<< "${RUSTFLAGS//$'\n'/ }"
    local flag
    for flag in ${caller_flags[@]+"${caller_flags[@]}"}; do
      flags+="${flags:+${separator}}${flag}"
    done
  fi

  # Panic messages can retain source locations even in stripped WebAssembly.
  flags+="${flags:+${separator}}--remap-path-prefix=${source_root}=/workspace"
  flags+="${separator}--remap-path-prefix=${cargo_root}=/cargo"
  flags+="${separator}--remap-path-prefix=${sysroot}=/rust"
  export CARGO_ENCODED_RUSTFLAGS="${flags}"
}
