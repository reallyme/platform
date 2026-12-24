// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use super::super::{CallOptions, ClientConfig, ClientTransport, UnaryResponse};
use super::ServerStream;
use crate::codec::{JsonDeserialize, JsonSerialize};
use crate::{CodecFormat, ConnectError, Protocol, Spec};
use buffa::sensitive::{GuardedOwnedView, ZeroizeOnDrop};
use buffa::{Message, ViewLifetimeParametric, ViewReborrow};

fn decode_options(config: &ClientConfig, options: CallOptions) -> buffa::DecodeOptions {
    let options = super::super::effective_options(config, options);
    let decode = options.decode_options().reject_unknown_fields();
    match options.max_message_size {
        Some(limit) => decode.with_max_message_size(limit),
        None => decode,
    }
}

fn guarded_config(
    config: &ClientConfig,
    options: &CallOptions,
) -> Result<ClientConfig, ConnectError> {
    if config.codec_format != CodecFormat::Proto || config.protocol != Protocol::Connect {
        return Err(ConnectError::unimplemented(
            "guarded RPC requires Connect protobuf",
        ));
    }
    let headers = [&config.default_headers, &options.headers];
    if config.request_compression.is_some()
        || options.compress == Some(true)
        || headers.iter().any(|headers| {
            [
                "content-encoding",
                "connect-content-encoding",
                "accept-encoding",
                "connect-accept-encoding",
                "content-type",
                "connect-protocol-version",
            ]
            .iter()
            .any(|name| headers.contains_key(*name))
        })
    {
        return Err(ConnectError::unimplemented(
            "guarded RPC requires transport-owned protocol headers and identity encoding",
        ));
    }
    let mut config = config.clone();
    config.compression = crate::compression::CompressionRegistry::new();
    Ok(config)
}

fn decode_guarded_response<V: ViewLifetimeParametric>(
    wire: bytes::Bytes,
    _format: CodecFormat,
    options: &buffa::DecodeOptions,
) -> Result<GuardedOwnedView<V>, ConnectError> {
    GuardedOwnedView::decode(&wire, &options.clone().reject_unknown_fields())
        .map_err(crate::guarded::response_view_error)
}

include!("../guarded/generated/sdk_guarded_client_call.rs");

async fn call_unary_impl<T, Req, V>(
    transport: &T,
    config: &ClientConfig,
    spec: Spec,
    request: Req,
    options: CallOptions,
) -> Result<UnaryResponse<GuardedOwnedView<V>>, ConnectError>
where
    T: ClientTransport,
    <T::ResponseBody as crate::http_body::Body>::Error: core::fmt::Display,
    Req: Message + JsonSerialize + ZeroizeOnDrop,
    V: ViewLifetimeParametric + ZeroizeOnDrop + Send,
    V::Owned: Message + JsonDeserialize + ZeroizeOnDrop,
{
    let config = guarded_config(config, &options)?;
    super::super::call_unary_with_decoder(
        transport,
        &config,
        spec.with_guarded_payload(),
        request,
        options,
        decode_guarded_response::<V>,
    )
    .await
}

async fn call_server_stream_impl<T, Req, V>(
    transport: &T,
    config: &ClientConfig,
    spec: Spec,
    request: Req,
    options: CallOptions,
) -> Result<ServerStream<T::ResponseBody, V>, ConnectError>
where
    T: ClientTransport,
    <T::ResponseBody as crate::http_body::Body>::Error: core::fmt::Display,
    Req: Message + JsonSerialize + ZeroizeOnDrop,
    V: ViewLifetimeParametric + ZeroizeOnDrop + Send,
    V::Owned: Message + JsonDeserialize + ZeroizeOnDrop,
{
    let config = guarded_config(config, &options)?;
    let decode = decode_options(&config, options.clone());
    let inner = super::super::call_server_stream(
        transport,
        &config,
        spec.with_guarded_payload(),
        request,
        options,
    )
    .await?;
    Ok(ServerStream::new(inner, decode))
}

impl<V> UnaryResponse<GuardedOwnedView<V>>
where
    V: ViewReborrow + ZeroizeOnDrop,
    V::Owned: ZeroizeOnDrop,
{
    fn view_impl(&self) -> &V::Reborrowed<'_> {
        self.body.view()
    }

    fn into_owned_impl(self) -> Result<V::Owned, ConnectError> {
        self.body
            .to_owned_message()
            .map_err(crate::guarded::response_decode_error)
    }

    fn into_owned_parts_impl(
        self,
    ) -> Result<(http::HeaderMap, V::Owned, http::HeaderMap), ConnectError> {
        let body = self
            .body
            .to_owned_message()
            .map_err(crate::guarded::response_decode_error)?;
        Ok((self.headers, body, self.trailers))
    }
}
