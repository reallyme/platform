// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: Apache-2.0

//! Transport adapters for generated messages whose storage is wiped on drop.

mod buffer;
mod protocol;
mod request;
mod router;
mod wire;

pub(crate) use buffer::{WipingBuffer, wiping_bytes};
pub(crate) use protocol::{admit_request, admit_response};
pub use request::ServiceRequest;
pub use router::{view_handler_fn, view_streaming_handler_fn};
pub use wire::{
    decode_borrowed_request_view, encode_view_body, encode_view_body_segments, request_proto_bytes,
};
pub(crate) use wire::{
    encode_message_proto, response_decode_error, response_view_error, view_error,
};
