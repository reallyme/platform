// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

// Generated from reallyme/platform/sdk/v1/connectrpc_sdk_guarded_wire.proto. Do not edit.

/// Copy inbound protobuf bytes into bounded storage that wipes on final release.
///
/// The caller retains responsibility for the original transport input. JSON is
/// rejected before parsing so it cannot introduce an unguarded conversion path.
pub fn request_proto_bytes<M: buffa::Message + ZeroizeOnDrop>(
    request: Bytes,
    format: CodecFormat,
    options: &DecodeOptions,
) -> Result<Bytes, ConnectError> {
    request_proto_bytes_impl::<M>(request, format, options)
}

/// Encode directly into wiping storage; no shared unguarded staging allocation.
pub fn encode_view_body<'a, V: ViewEncode<'a>>(
    view: &V,
    codec: CodecFormat,
) -> Result<Bytes, ConnectError> {
    encode_view_body_impl::<V>(view, codec)
}

/// Keep response encoding in a wiping owner rather than borrowing a shared body.
pub fn encode_view_body_segments<'a, V: ViewEncode<'a>>(
    view: &V,
    _backing: &[u8],
    codec: CodecFormat,
) -> Result<EncodedBody, ConnectError> {
    encode_view_body_segments_impl::<V>(view, _backing, codec)
}

/// Decode a guarded borrowed request under strict unknown-field admission.
pub fn decode_borrowed_request_view<'a, V: buffa::MessageView<'a>>(
    body: &'a [u8],
    options: &DecodeOptions,
) -> Result<V, ConnectError> {
    decode_borrowed_request_view_impl::<V>(body, options)
}
