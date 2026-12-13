// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

use crate::{CodecFormat, ConnectError, EncodedBody, ErrorCode};
use buffa::sensitive::{GuardedViewError, ZeroizeOnDrop, Zeroizing};
use buffa::{DecodeError, DecodeOptions, EncodeSink, SizeCache, ViewEncode};
use bytes::Bytes;

#[derive(Debug, thiserror::Error)]
enum ErrorReason {
    #[error("guarded transport allocation failed")]
    Allocation,
    #[error("guarded transport size limit exceeded")]
    SizeLimit,
    #[error("guarded transport encoding length mismatch")]
    EncodingLength,
    #[error("invalid guarded protobuf message")]
    Decode,
    #[error("invalid guarded protobuf response")]
    ResponseDecode,
    #[error("guarded transport requires the protobuf codec")]
    Codec,
}

impl ErrorReason {
    fn into_transport(self) -> ConnectError {
        let (code, message) = match self {
            Self::Allocation => (
                ErrorCode::ResourceExhausted,
                "guarded transport allocation failed",
            ),
            Self::SizeLimit => (
                ErrorCode::ResourceExhausted,
                "guarded transport size limit exceeded",
            ),
            Self::EncodingLength => (
                ErrorCode::Internal,
                "guarded transport encoding length mismatch",
            ),
            Self::Decode => (
                ErrorCode::InvalidArgument,
                "invalid guarded protobuf message",
            ),
            Self::ResponseDecode => (ErrorCode::Internal, "invalid guarded protobuf response"),
            Self::Codec => (
                ErrorCode::Unimplemented,
                "guarded transport requires the protobuf codec",
            ),
        };
        ConnectError::new(code, message)
    }
}

pub(crate) fn decode_error(error: DecodeError) -> ConnectError {
    match error {
        DecodeError::ElementMemoryLimitExceeded | DecodeError::MessageTooLarge => {
            ErrorReason::SizeLimit.into_transport()
        }
        _ => ErrorReason::Decode.into_transport(),
    }
}

pub(crate) fn view_error(error: GuardedViewError) -> ConnectError {
    match error {
        GuardedViewError::SizeLimit => ErrorReason::SizeLimit.into_transport(),
        GuardedViewError::Allocation => ErrorReason::Allocation.into_transport(),
        GuardedViewError::EncodingLength => ErrorReason::EncodingLength.into_transport(),
        GuardedViewError::Decode(error) => decode_error(error),
        _ => ErrorReason::Decode.into_transport(),
    }
}

struct WireOwner(Zeroizing<Vec<u8>>);

impl ZeroizeOnDrop for WireOwner {}

impl AsRef<[u8]> for WireOwner {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

struct WireSink {
    bytes: Zeroizing<Vec<u8>>,
    expected: usize,
    overrun: bool,
}

impl WireSink {
    fn reserve(expected: usize) -> Result<Self, ConnectError> {
        let mut bytes = Zeroizing::new(Vec::new());
        bytes
            .try_reserve_exact(expected)
            .map_err(|_| ErrorReason::Allocation.into_transport())?;
        Ok(Self {
            bytes,
            expected,
            overrun: false,
        })
    }

    fn finish(self) -> Result<Bytes, ConnectError> {
        if self.overrun || self.bytes.len() != self.expected {
            return Err(ErrorReason::EncodingLength.into_transport());
        }
        Ok(Bytes::from_owner(WireOwner(self.bytes)))
    }
}

impl EncodeSink for WireSink {
    fn put_u8(&mut self, value: u8) {
        self.put_slice(core::slice::from_ref(&value));
    }
    fn put_slice(&mut self, bytes: &[u8]) {
        if !self.overrun
            && self
                .bytes
                .len()
                .checked_add(bytes.len())
                .is_some_and(|length| length <= self.expected)
        {
            self.bytes.extend_from_slice(bytes);
        } else {
            self.overrun = true;
        }
    }
    fn put_u32_le(&mut self, value: u32) {
        self.put_slice(&value.to_le_bytes());
    }
    fn put_u64_le(&mut self, value: u64) {
        self.put_slice(&value.to_le_bytes());
    }
}

/// Copy inbound protobuf bytes into bounded storage that wipes on final release.
///
/// The caller retains responsibility for the original transport input. JSON is
/// rejected before parsing so it cannot introduce an unguarded conversion path.
pub fn request_proto_bytes<M: buffa::Message + ZeroizeOnDrop>(
    request: Bytes,
    format: CodecFormat,
    options: &DecodeOptions,
) -> Result<Bytes, ConnectError> {
    let _message = core::marker::PhantomData::<M>;
    if format != CodecFormat::Proto {
        return Err(ErrorReason::Codec.into_transport());
    }
    if request.len() > options.max_message_size() {
        return Err(ErrorReason::SizeLimit.into_transport());
    }
    let mut sink = WireSink::reserve(request.len())?;
    sink.put_slice(&request);
    sink.finish()
}

/// Encode directly into wiping storage; no shared unguarded staging allocation.
pub fn encode_view_body<'a, V: ViewEncode<'a>>(
    view: &V,
    codec: CodecFormat,
) -> Result<Bytes, ConnectError> {
    if codec != CodecFormat::Proto {
        return Err(ErrorReason::Codec.into_transport());
    }
    let mut cache = SizeCache::new();
    let checked = buffa::checked_encode_size(view.compute_size(&mut cache))
        .map_err(|_| ErrorReason::SizeLimit.into_transport())?;
    let size = usize::try_from(checked).map_err(|_| ErrorReason::SizeLimit.into_transport())?;
    let mut sink = WireSink::reserve(size)?;
    view.write_to(&mut cache, &mut sink);
    sink.finish()
}

/// Keep response encoding in a wiping owner rather than borrowing a shared body.
pub fn encode_view_body_segments<'a, V: ViewEncode<'a>>(
    view: &V,
    _backing: &[u8],
    codec: CodecFormat,
) -> Result<EncodedBody, ConnectError> {
    encode_view_body(view, codec).map(EncodedBody::from)
}

/// Encode an owned protobuf message without creating an unguarded wire vector.
pub(crate) fn encode_message_proto<M: buffa::Message>(message: &M) -> Result<Bytes, ConnectError> {
    let mut cache = SizeCache::new();
    let checked = buffa::checked_encode_size(message.compute_size(&mut cache))
        .map_err(|_| ErrorReason::SizeLimit.into_transport())?;
    let size = usize::try_from(checked).map_err(|_| ErrorReason::SizeLimit.into_transport())?;
    let mut sink = WireSink::reserve(size)?;
    message.write_to(&mut cache, &mut sink);
    sink.finish()
}

/// Decode a guarded borrowed request under strict unknown-field admission.
pub fn decode_borrowed_request_view<'a, V: buffa::MessageView<'a>>(
    body: &'a [u8],
    options: &DecodeOptions,
) -> Result<V, ConnectError> {
    options
        .clone()
        .reject_unknown_fields()
        .decode_view(body)
        .map_err(decode_error)
}

pub(crate) fn response_decode_error(error: DecodeError) -> ConnectError {
    match error {
        DecodeError::ElementMemoryLimitExceeded | DecodeError::MessageTooLarge => {
            ErrorReason::SizeLimit.into_transport()
        }
        _ => ErrorReason::ResponseDecode.into_transport(),
    }
}

pub(crate) fn response_view_error(error: GuardedViewError) -> ConnectError {
    match error {
        GuardedViewError::Decode(error) => response_decode_error(error),
        _ => view_error(error),
    }
}

#[cfg(test)]
#[path = "wire_tests.rs"]
mod tests;
