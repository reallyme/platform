# Changelog

## 0.6.0

- Upgrade ReallyMe Codec to 0.5.2 and Crypto to 0.6.1.
- Upgrade ReallyMe Buffa to 0.1.5. Use the matching Rust generator and packaging plugins
  when regenerating contracts.
- Limit encoded Typesense upserts and imports to 64 MiB per request, including NDJSON
  line endings. Split larger imports into smaller batches.
- Match listener bind failures through `reallyme_server_kit::runtime::RuntimeListenerBindErrorReason`.
  Construct route policies with `allow_by_default` or `deny_by_default` instead of `new`.
- FoundationDB tenant errors and debug output now omit tenant names.
- On macOS, set `FDB_CLIENT_LIB_PATH` before building if your FoundationDB client is
  outside `/usr/local/lib`, including Homebrew installations in `/opt/homebrew/lib`.
- Run `example-server` as a binary. The example no longer exposes a library target.

## 0.5.5

- Add opt-in HTTP/3 for native HTTP, Connect and MCP routes. Enable `http3`
  in Server Kit or MCP Kit, or `server-http3` in the facade. Configure TLS
  and expose the same port over UDP and TCP.
- Add optional native mTLS listeners, pooled HTTP/2 clients and single-attempt
  JSON and unary Connect webhooks. Native MCP hosts can enable `webhook`.
- Bound Connect, SSE and gRPC streams by concurrency, lifetime, idle time and
  downstream stalls. Register tonic streams with `with_streaming_method`.
  Ordinary requests retain capacity until their response body completes.
  Caller timeouts cannot extend the ten-minute default for ordinary HTTP
  response bodies or unary gRPC calls. Hosts can set a different unary gRPC
  maximum with `with_deadline_policy`.
- Worker MCP sessions bound each SSE response and release it on cancellation.
  Configure SDK keepalives below the idle limit. Stateless tools can forward
  the optional request signal to cancellable host operations.
- Retain OAuth scopes for request-local MCP authorization and allow hosts
  to advertise operation scopes.

## 0.5.4

- Support up to 128 fields in Typesense response projections.
- Add bounded exact inclusion and exclusion filters for Typesense text lists.
- Add a typed additive compatibility check for Typesense collection schemas.

## 0.5.3

- Publish the Rust MCP Kit for native and Worker Streamable HTTP.
  Bound upload time and frame count, reject ambiguous request fields, and
  support opt-in sessions on both runtimes.
- License the MCP Worker adapter under MIT OR Apache-2.0.
- Update ReallyMe Codec to 0.4.9, ReallyMe Crypto to 0.5.7, Rustls to 0.23.49,
  Tokio to 1.54.2, and Tonic to 0.14.10 while retaining Rust 1.100.0 support.
- Use Release Readiness 0.9.18 for CI and crate publication.

## 0.5.2

- Add an opt-in Connect signing route that grants one authenticated workload
  access to one pinned HSM key. Bound the signing request size before decode.
- Redact principal identifiers in debug output and erase their owned storage
  when dropped.
- Expose active gateway rate limits to authorized operators on a loopback
  listener.
- Add request-bound terminal response admission for native HTTP hosts.
- Refresh Rust dependencies, including ReallyMe Codec 0.4.8 and ReallyMe
  Crypto 0.5.5.

## 0.5.1

- Add guarded Connect protobuf transport with bounded framing and preserve
  response metadata when mapping protobuf application failures.
- Add `reallyme-hsm-kit` and the optional Platform `hsm` feature for signing
  through host-provided backends. The HSM Connect adapter requires key
  authorization before signing.
- Add OAuth token introspection for MCP in the native server kit and the
  private Worker MCP package. Both adapters use the same protobuf contract.
- Support bounded HTTPS GET requests in the native application kit.
- Update ReallyMe Crypto to 0.5.3 and Release Readiness to 0.9.17.

## 0.5.0

- Replace JWT, NKey seed, and credentials-file NATS authentication with
  `JetStreamCredentials::MutualTls`. Migrate broker identities and permissions
  to certificate mapping before upgrading; token authentication remains supported.
- Replace the Worker SDK with a WebAssembly adapter using standard Web APIs.
  Worker builds require `wasm-bindgen-cli` 0.2.130. Body reads enforce byte,
  frame and time limits; cancelled exchanges cancel their host streams.
- Replace server-kit HTTP testing re-exports with a bounded Tower transport.
  Requests return `Result<TestResponse, TestHttpErrorReason>`; use explicit
  assertions and handle JSON/text decoding errors. `TestServerBuilder`,
  `TestServerConfig` and `Transport` are removed. Use Reqwest for listener tests.

- Define shared app metadata and application failure reasons in protobuf schemas.
  Metadata JSON follows ProtoJSON omission rules; legacy JSON remains readable.
- Include protobuf failure details in native HTTP, Connect and Worker application
  errors. Regenerate HTTP bindings for clients that reject unknown JSON fields.
  In-process example errors distinguish disabled operations and invalid
  metric configuration; update exhaustive `ExampleContractError` and
  `ExampleContractErrorKind` matches.
- Generate RPC identity constants from protobuf descriptors and use ReallyMe
  Buffa 0.1.3 throughout generated contracts and Connect transport.
- Update ReallyMe Crypto to 0.5.1 and Codec to 0.4.7, accepting later compatible
  patches. Update async-nats to 0.53 and permit plaintext loopback connections
  only under the explicitly disabled TLS policy.
- Message-ID helpers stream through a zeroizing hasher and return
  `Result<String, MessageIdErrorReason>`; callers must propagate or handle errors.
  Existing message IDs and S3 signature encodings are unchanged.
  Update exhaustive `JetStreamError` and `JetStreamErrorReason` matches for
  `MessageIdGenerationFailed`.

## 0.4.0

- Use ReallyMe Buffa 0.1.2 for generated contracts and the example Connect
  transport. Protobuf field numbers and RPC paths are unchanged.
- Encode native and Worker HTTP responses with ProtoJSON while preserving
  published JSON shapes.
- Write protobuf tenant metadata, reservations, and deletion intents while
  retaining readers for historical formats. Upgrade application readers and
  operator binaries together before enabling 0.4.0 writes on a shared cluster.
- Add durable deletion, recovery, takeover, and tombstone reclamation to
  `fdb-tenant-admin`. Recovery verifies the original tenant ID after name reuse.
- Enforce transaction budgets before callbacks and commit submission. Reject
  duplicate gRPC timeout metadata.
- Add `FdbSetupErrorReason::ClusterIdentityUnavailable` and
  `GrpcDeadlineErrorReason::DuplicateTimeout`; update exhaustive matches.
- Require Rust 1.100.0. Update ReallyMe Crypto to 0.4.2 and Worker runtime/build
  tools to 0.9.0.

## 0.3.5

- Support Typesense 30 collection schema responses and omit absent default sort
  fields from collection creation.
- Test service compatibility with NATS 2.15.2, PostgreSQL 18, Typesense 30.2,
  and Valkey 9.1.3.
- Refresh compatible Rust dependencies and Worker tooling.

## 0.3.4

- Update ReallyMe Codec to 0.3.2 and Crypto to 0.3.17.
- Require Rust 1.99.1 and refresh compatible dependencies.

## 0.3.3

- Update `reallyme-crypto` and its component crates to 0.3.13.

## 0.3.2

- Preserve the 0.3.1 `websocket_same_origin` signature; use
  `websocket_same_origin_with_external_origin` for URI-aware checks.
- Release closed gRPC connection tasks promptly. Regenerate inbound gRPC request
  and trace IDs; callers must read server-generated IDs from responses or logs.
- Bound rate-limit source churn without resetting existing token debt. New
  sources share bounded overflow allowances. Overcommitted tiers share the
  registry capacity independently of registration order.
- Preserve active HTTP/2 WebSockets during keep-alive retirement and permit
  progressing socket writes. Validate configurable HTTP transport deadlines.
- Add per-listener gRPC keepalive, first-request, idle, age, and age-grace
  deadlines. Retirement sends GOAWAY and permits draining until the grace cap.
- Preserve typed WebSocket close codes 1002, 1007, and 1009. Add a bounded
  message-handler deadline separate from outbound socket-write limits.
- Align Worker Connect oversized-body responses with native status 413 and
  resource-exhausted errors. Permit browser Connect preflight headers.
- Require raw and decoded paths to select the same route-visibility rule;
  reject ambiguous separators, percent signs, NUL, dot segments, and malformed
  escapes. Accept validated forwarded-client chains with ports and unspecified
  identities; use the nearest proxy's external host and scheme.
- Close over-cap sockets without blocking the listener accept loop.
- Add `fdb-tenant-admin id` and `recover-delete`. Deletion attempts metadata
  restoration on failure; manual recovery requires a trusted recorded tenant ID
  and an empty reserved metadata namespace. Interrupted provisioning still
  requires explicit repair of an empty tenant.
- Reject read-policy mutations even when the callback ignores the returned
  error, while preserving the existing data-error enum and `clear` signatures.
- Ignore discovered servers for explicit plaintext NATS connections. Native TLS
  clients use host roots, falling back to bundled roots only when the host store
  is empty. App-kit HTTPS, S3, Typesense, and NATS accept exclusive custom roots.
- Install ring for Valkey TLS when the host has not selected a crypto provider.
- Require HTTPS for service locators and Tailscale resolution. Accept validated
  multi-label custom DNS suffixes. Reject bare CR line endings in JSONC.
- Use the active shutdown mode's listener drain budget. Join overdue HTTP
  connection tasks before app cleanup.
- Serve HTTP during critical-task startup; `/readyz` remains unavailable until
  startup completes. Liveness, app routes, and `/metrics` can respond meanwhile.
  Saturated gRPC methods return `RESOURCE_EXHAUSTED`.
- Load Worker protobuf DTOs without the native Connect router dependency and
  refresh compatible dependencies.

## 0.3.1

- Exempt trusted proxies and loopback sidecars from the per-source TCP cap while
  retaining the global cap. Make both limits configurable per listener.
- Close excess sockets promptly. Retire idle HTTP/gRPC connections after 60
  seconds and stalled HTTP writes after 30 seconds, retaining the drain window.
- Bound rate-limit source tables and configure IPv6 grouping from `/48` through
  `/128`, with `/64` as the default.
- Use route-wide admission for WebSockets without a source IP. A failed HTTP
  connection task no longer terminates its listener; age retirement drains
  connections gracefully.
- Reject ambiguous paths and multiple `Forwarded` field lines from trusted peers.
- Refuse FoundationDB deletion when application data remains and clear kit
  metadata before removing an empty tenant.
- Use the supported Worker header API and include both licenses in crate archives.

## 0.3.0

- The facade has no default integrations. Select `server-connect` and
  `server-websocket` separately from `native-server`. `s3` exposes contracts;
  clients require `s3-native-client` or `s3-worker-client`.
- FoundationDB connection initialization is `unsafe`: retain the network
  runtime for all handles and drop them before process exit. Application
  transactions use validated keys/ranges; tenant administration requires
  `tenant-admin`, and the raw database accessor is removed.
- Construct server-kit `CorsConfig` through its methods rather than matching
  enum variants. Non-loopback HTTP origins are rejected.
- `AppPortError` is non-exhaustive and no longer carries provider-specific
  variants. App-kit HTTPS requires `native-http`.
- Construct Typesense clients through validated `TypesenseConnector` config.
  Search builders use `SearchFields`, `SearchQueryWeights`, and `CollectionName`;
  multi-search and filter combinators are fallible.
- Native S3 client construction is fallible. Signed requests borrow validated
  inputs. Native S3 and Typesense require usable TLS trust roots.
- NATS requires TLS by default; plaintext opt-in is limited to local development.
  Test helpers require `testing`. Minimal native containers need a CA bundle or
  `SSL_CERT_FILE`.
- HTTP listeners reject gRPC and gRPC-Web content types; use a gRPC listener.
  Add global/per-source TCP caps, first-request deadlines, and stricter proxy
  and route policies.
- `/healthz` waits for critical application startup. Version 0.3.2 changes this
  behavior; use `/readyz` to gate traffic.
- Require Rust 1.99.0.
