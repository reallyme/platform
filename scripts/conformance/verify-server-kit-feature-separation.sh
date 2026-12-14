#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
# SPDX-License-Identifier: MIT OR Apache-2.0

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${repo_root}"

features=(http http3 connect mtls mtls-http2-client webhook websocket metrics testing tonic-grpc)

printf 'Checking reallyme-server-kit without default features\n'
cargo check -p reallyme-server-kit --no-default-features

for feature in "${features[@]}"; do
  printf 'Checking reallyme-server-kit feature %s\n' "${feature}"
  cargo check -p reallyme-server-kit --no-default-features --features "${feature}"
done

cargo check -p reallyme-platform --no-default-features --features server-http3
cargo check -p reallyme-platform --no-default-features --features server-webhook
cargo check -p reallyme-platform --no-default-features --features server-mtls-http2-client
cargo check -p reallyme-platform --no-default-features --features server-mtls,tonic-grpc
cargo check -p reallyme-mcp-kit --no-default-features --features native
cargo check -p reallyme-mcp-kit --no-default-features --features http3
cargo check -p reallyme-mcp-kit --no-default-features --features webhook
cargo check -p reallyme-mcp-kit --no-default-features --features worker

# Run the JSON opt-in in isolation so Cargo cannot change the accepted wire
# formats of the workspace's protobuf-only services through feature unification.
cargo test --locked -p reallyme-server-kit --no-default-features \
  --features mtls,connectrpc/json --lib native_mtls_multiplexes_connect_duplex_and_unary
