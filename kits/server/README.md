# reallyme-server-kit

Native HTTP, Connect RPC, optional gRPC, readiness, shutdown, tracing, metrics,
and managed tasks. Run the [example server](../../servers/example/) for a
listener-backed application.

Default features enable HTTP, Connect, WebSockets, and metrics. `tonic-grpc`
adds a separate gRPC listener; `testing` adds test helpers. The facade's
`native-server` feature does not enable Connect or WebSockets: select those
facade features separately.

Mount generated Connect services through the app router. Keep the Connect
runtime and protobuf generator on the same Buffa implementation. For contracts
generated with ReallyMe Buffa, pin the [Platform Connect runtime][connect-runtime]
to a compatible Git revision. The crates.io release of `connectrpc` 0.9.1 uses
upstream Buffa traits.

[connect-runtime]: https://github.com/reallyme/platform/tree/main/conformance/contracts/vendor/connectrpc

## Listener configuration

Set allowed hosts, trusted proxy ranges, route visibility, body limits, and
rate limits before accepting external traffic. Non-loopback binds in the
reference server require a host allowlist. Its JSONC accepts `allowed_hosts`,
`trusted_proxy_ranges`, `external_origin_policy`, and
`connection_limits` with `max_live` and `max_per_source`.

`ConnectionLimitConfig` defaults to 2,048 live connections and 64 per source.
Trusted proxies and loopback peers are exempt from the per-source cap, but not
from the global cap. Excess sockets are closed.

Select one forwarded-header family: `X-Forwarded-*` by default, or `Forwarded`.
Configure trusted peer ranges before enabling forwarded host or scheme handling.
Use normalized request extensions in app handlers; raw forwarded headers are
not a trusted client identity. Strict consistency mode rejects mixed families.

Keep the sum of rate-limit tier `max_distinct_sources` at or below 25,000 per
listener. Overcommitted tiers share that fixed capacity; excess identities use
bounded overflow allowances. The `reallyme_rate_limit_overflow_decisions_total`
counter records allowed and rejected overflow decisions. IPv6 grouping defaults
to `/64`; `with_ipv6_source_prefix_len` accepts `/48` through `/128`.

## Timeouts and readiness

Use `HttpServerConfig::with_transport_timeouts` with validated
`HttpTransportTimeouts`. Defaults include 60-second idle and 30-second
stalled-write limits. Configure connection age and drain grace for long-lived
streams. After a response body finishes, idle retirement allows at least the
stalled-write deadline to flush queued bytes.

For gRPC, `GrpcServerSpec::with_transport_timeouts` accepts keepalive,
first-request, idle, age, and age-grace limits. The age-grace deadline can
terminate unfinished calls. Retry only operations that are safe to replay.
Read request and trace IDs from server responses; the listener replaces inbound
correlation IDs.

Route traffic using `/readyz`. HTTP listeners can respond while startup checks
are still running, and readiness is withdrawn before shutdown drains requests.
For native client authentication, enable `mtls` and set
`with_mutual_tls` on the HTTP or gRPC spec. Authorize the verified leaf in
`VerifiedClientCertificate` on every call. Terminate TLS upstream for plaintext
listeners. Direct TLS clients must negotiate `h2` with ALPN for HTTP/2.
Clients without ALPN can use HTTP/1.x.

For HTTP/3, enable `http3` and call
`config.with_http3_config(Http3ServerConfig::enable()?)` on the HTTP config. Supply
`ListenerServerTls` via `HttpServerSpec::with_server_tls` or require client
certificates with `with_mutual_tls`. Both transports share the identity, routes
and connection limits. Allow UDP and TCP on the same externally reachable port.
A failed UDP bind prevents startup. HTTPS advertises HTTP/3 with `Alt-Svc`
for five minutes and still accepts HTTP/2 and HTTP/1.1. Native gRPC uses HTTP/2.
WebSockets continue to use TCP. The request header byte limit also bounds
HTTP/3 wire bytes through the initial HEADERS frame. Send authentication,
forwarding and content metadata in the initial headers. HTTP/3 rejects these
fields in trailers. HTTP/3 cancels a response producer when its
client stops reading the stream with QUIC `STOP_SENDING`. A graceful drain
waits for outstanding response acknowledgments within the configured deadlines.
After 128 interrupted exchanges on one connection, the listener drains it.
Clients should reconnect and retry only operations that are safe to replay.

Use `mtls-http2-client` for outbound HTTP/2 RPCs. Provision a separate
`MutualTlsHttp2Client` per upstream authority and client identity. Clones share
a pool with at most 128 requests waiting for response headers. The request
deadline covers headers. Apply stream limits to the returned body.

Set `with_stream_limits` on HTTP and gRPC configs to bound simultaneous streams,
lifetime, producer silence, and downstream stalls. The default stream pool matches
the request limit and uses 600, 120, and 30 seconds respectively. Streaming Connect
and SSE responses share the HTTP pool. POST handlers that may return SSE should
call `try_reserve` on the `HttpStreamAdmission` request extension before starting
work with side effects. Declare tonic streams with `GrpcAppRoutes::with_streaming_method`.
Ordinary replies hold request capacity through the response body, even with a
known content length. Ordinary HTTP bodies have a ten-minute lifetime from
response headers. Unary gRPC calls have a ten-minute lifetime from admission
unless the host sets a different maximum with `with_deadline_policy`. Caller
deadlines can shorten these limits. Set codec message limits and plan for reconnects.
Use HTTP/2 or HTTP/3 for bidirectional Connect streams. Enable the Connect codec's `json` feature
only for services that accept JSON. Guarded protobuf routes remain binary-only.

The `webhook` feature provides one mTLS attempt per call. Use
`WebhookEndpoint::deliver` for unary Connect or `JsonWebhookEndpoint::new` to bind
a plain JSON POST path at provisioning time. JSON delivery accepts a complete
2xx response. Both transports cap events at 4 MiB and replies at 4 KiB.
To dispatch Connect callbacks through a private listener, mount `relay_route`
for each generated method and authorize the verified worker and method in
`WebhookDirectory`. The relay reserves capacity before reading the event and
rechecks the binding before forwarding and returning an acknowledgement.
Revocation cannot recall an event already sent to the receiver.
Receivers must verify and authorize the sender. Apps own
registration, event selection, acknowledgement validation, checkpoints and replay.

## Examples and tests

The composition-only example constructs routes and shuts down its task; it does
not bind a socket:

```sh
cargo run -p reallyme-server-kit --example minimal_server
scripts/conformance/verify-server-kit-feature-separation.sh
```

The `testing` feature provides an in-process Tower `TestServer`. Requests and
JSON/text decoding return typed errors. The default exchange deadline is ten
seconds and each body is limited to 2 MiB; `TestServer::with_limits` accepts
explicit limits. It does not open a socket. Use Reqwest for listener integration
tests that need transport behavior.

See [Building and testing](../../docs/guides/validation.md) for workspace checks.
