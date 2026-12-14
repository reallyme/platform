# reallyme-platform

The facade re-exports app-kit and selected runtime and infrastructure kits.
Its default feature set is empty.

```sh
cargo add reallyme-platform
cargo add reallyme-platform --features native-server
cargo add reallyme-platform --features postgres,nats
```

Select `server-connect`, `tonic-grpc`, or `server-websocket` for native transports.
Use `server-http3` for optional QUIC alongside HTTPS on the same port.
Use `server-mtls` for client-authenticated listeners and `server-webhook` for
outbound mTLS callbacks using unary Connect or plain JSON POST.
Use `server-mtls-http2-client` for outbound HTTP/2 RPCs over mTLS. S3 client
features are `s3-native-client` and `s3-worker-client`; `s3` alone exposes contracts.
See the [Platform repository](https://github.com/reallyme/platform) for examples.
