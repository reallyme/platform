// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

declare module '*.wasm' {
  const wasmModule: WebAssembly.Module;
  export default wasmModule;
}
