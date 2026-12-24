// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Quinn request streams with per-response cancellation and delivery signals.
//!
//! The standard h3-quinn adapter owns the raw send stream privately. Retain
//! Quinn's stopped future before handing a request to h3 so a quiet producer
//! can be dropped without waiting for a write. Control and QPACK streams still
//! use the standard adapter.

use std::{
    pin::{Pin, pin},
    task::{Context, Poll, ready},
};

use bytes::{Buf, Bytes};
use futures_util::{Stream, StreamExt, stream};
use h3::{
    error::Code,
    quic::{
        BidiStream, Connection, ConnectionErrorIncoming, OpenStreams, RecvStream, SendStream,
        StreamErrorIncoming, StreamId, WriteBuf,
    },
};
use quinn::{ConnectionError, ReadError, VarInt, WriteError};

type Accepted = Result<(quinn::SendStream, quinn::RecvStream), ConnectionError>;
type StoppedFuture =
    Pin<Box<dyn Future<Output = Result<Option<VarInt>, quinn::StoppedError>> + Send + Sync>>;

pub(super) struct Delivery {
    pub(super) id: StreamId,
    pub(super) stopped: StoppedFuture,
}

pub(super) struct RequestTransport {
    connection: quinn::Connection,
    control: h3_quinn::Connection,
    incoming: Pin<Box<dyn Stream<Item = Accepted> + Send + Sync>>,
    delivery: Option<Delivery>,
    header_limit: usize,
}

impl RequestTransport {
    pub(super) fn new(connection: quinn::Connection, header_limit: usize) -> Self {
        // Keep the accept future across polls so its notification survives
        // when a response or timer wins the connection's select.
        let incoming = stream::unfold(connection.clone(), |connection| async move {
            let accepted = connection.accept_bi().await;
            Some((accepted, connection))
        });
        Self {
            control: h3_quinn::Connection::new(connection.clone()),
            connection,
            incoming: Box::pin(incoming),
            delivery: None,
            header_limit,
        }
    }

    // HTTP/3 accepts a single resolver at a time. Take its signal before
    // polling accept again, without a separate queue or a stream ID map.
    pub(super) fn take_delivery(&mut self) -> Option<Delivery> {
        self.delivery.take()
    }
}

fn connection_error(error: ConnectionError) -> ConnectionErrorIncoming {
    match error {
        ConnectionError::TimedOut => ConnectionErrorIncoming::Timeout,
        ConnectionError::ApplicationClosed(close) => ConnectionErrorIncoming::ApplicationClose {
            error_code: close.error_code.into_inner(),
        },
        ConnectionError::ConnectionClosed(close) => ConnectionErrorIncoming::ConnectionClosed {
            error_code: close.error_code.into(),
        },
        _ => internal_error(),
    }
}

fn internal_error() -> ConnectionErrorIncoming {
    ConnectionErrorIncoming::ApplicationClose {
        error_code: Code::H3_INTERNAL_ERROR.value(),
    }
}

fn terminated(code: Code) -> StreamErrorIncoming {
    StreamErrorIncoming::StreamTerminated {
        error_code: code.value(),
    }
}

fn quic_code(code: u64) -> VarInt {
    VarInt::from_u64(code).unwrap_or(VarInt::MAX)
}

impl Connection<Bytes> for RequestTransport {
    type RecvStream = h3_quinn::RecvStream;
    type OpenStreams = Self;

    fn poll_accept_recv(
        &mut self,
        cx: &mut Context<'_>,
    ) -> Poll<Result<Self::RecvStream, ConnectionErrorIncoming>> {
        Connection::<Bytes>::poll_accept_recv(&mut self.control, cx)
    }

    fn poll_accept_bidi(
        &mut self,
        cx: &mut Context<'_>,
    ) -> Poll<Result<RequestIo, ConnectionErrorIncoming>> {
        let (send, recv) = ready!(self.incoming.poll_next_unpin(cx))
            .ok_or_else(internal_error)?
            .map_err(connection_error)?;
        let id = StreamId::try_from(u64::from(send.id())).map_err(|_| internal_error())?;
        self.delivery = Some(Delivery {
            id,
            stopped: Box::pin(send.stopped()),
        });
        Poll::Ready(Ok(RequestIo {
            input: Input { stream: recv, id },
            header_remaining: self.header_limit,
            output: Output {
                stream: send,
                id,
                pending: None,
                complete: false,
            },
        }))
    }

    fn opener(&self) -> Self {
        Self::new(self.connection.clone(), self.header_limit)
    }
}

impl OpenStreams<Bytes> for RequestTransport {
    type SendStream = h3_quinn::SendStream<Bytes>;
    type BidiStream = RequestIo;

    fn poll_open_bidi(
        &mut self,
        _: &mut Context<'_>,
    ) -> Poll<Result<RequestIo, StreamErrorIncoming>> {
        // HTTP/3 servers never initiate bidirectional request streams.
        Poll::Ready(Err(terminated(Code::H3_STREAM_CREATION_ERROR)))
    }

    fn poll_open_send(
        &mut self,
        cx: &mut Context<'_>,
    ) -> Poll<Result<Self::SendStream, StreamErrorIncoming>> {
        OpenStreams::<Bytes>::poll_open_send(&mut self.control, cx)
    }

    fn close(&mut self, code: Code, _reason: &[u8]) {
        // Parser diagnostics may contain peer-controlled values. Send only
        // the protocol error code across the transport boundary.
        self.connection.close(quic_code(code.value()), b"");
    }
}

pub(super) struct RequestIo {
    input: Input,
    header_remaining: usize,
    output: Output,
}

pub(super) struct Input {
    stream: quinn::RecvStream,
    id: StreamId,
}

pub(super) struct Output {
    stream: quinn::SendStream,
    id: StreamId,
    pending: Option<WriteBuf<Bytes>>,
    complete: bool,
}

impl BidiStream<Bytes> for RequestIo {
    type SendStream = Output;
    type RecvStream = Input;

    fn split(self) -> (Output, Input) {
        (self.output, self.input)
    }
}

const READ_CHUNK_LIMIT: usize = 64 * 1024;

impl Input {
    fn poll_chunk(
        &mut self,
        cx: &mut Context<'_>,
        limit: usize,
    ) -> Poll<Result<Option<Bytes>, StreamErrorIncoming>> {
        // Quinn's ordered, cancel-safe read preserves zero-copy chunks and
        // registers the stream waker even if this temporary future is dropped.
        let chunk = ready!(pin!(self.stream.read_chunk(limit, true)).poll(cx)).map_err(
            |error| match error {
                ReadError::Reset(code) => StreamErrorIncoming::StreamTerminated {
                    error_code: code.into_inner(),
                },
                ReadError::ConnectionLost(error) => StreamErrorIncoming::ConnectionErrorIncoming {
                    connection_error: connection_error(error),
                },
                _ => terminated(Code::H3_REQUEST_CANCELLED),
            },
        )?;
        Poll::Ready(Ok(chunk.map(|chunk| chunk.bytes)))
    }
}

impl RecvStream for Input {
    type Buf = Bytes;

    fn poll_data(
        &mut self,
        cx: &mut Context<'_>,
    ) -> Poll<Result<Option<Bytes>, StreamErrorIncoming>> {
        self.poll_chunk(cx, READ_CHUNK_LIMIT)
    }

    fn stop_sending(&mut self, code: u64) {
        // A closed stream has already reached the requested terminal state.
        let _ = self.stream.stop(quic_code(code));
    }

    fn recv_id(&self) -> StreamId {
        self.id
    }
}

impl SendStream<Bytes> for Output {
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), StreamErrorIncoming>> {
        if let Some(data) = &mut self.pending {
            while data.has_remaining() {
                let chunk = data.chunk();
                let written =
                    ready!(Pin::new(&mut self.stream).poll_write(cx, chunk)).map_err(|error| {
                        match error {
                            WriteError::Stopped(code) => StreamErrorIncoming::StreamTerminated {
                                error_code: code.into_inner(),
                            },
                            WriteError::ConnectionLost(error) => {
                                StreamErrorIncoming::ConnectionErrorIncoming {
                                    connection_error: connection_error(error),
                                }
                            }
                            _ => terminated(Code::H3_REQUEST_CANCELLED),
                        }
                    })?;
                if written == 0 || written > chunk.len() {
                    return Poll::Ready(Err(terminated(Code::H3_INTERNAL_ERROR)));
                }
                data.advance(written);
            }
        }
        self.pending = None;
        Poll::Ready(Ok(()))
    }

    fn send_data<T: Into<WriteBuf<Bytes>>>(&mut self, data: T) -> Result<(), StreamErrorIncoming> {
        if self.pending.is_some() || self.complete {
            return Err(terminated(Code::H3_INTERNAL_ERROR));
        }
        self.pending = Some(data.into());
        Ok(())
    }

    fn poll_finish(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), StreamErrorIncoming>> {
        ready!(self.poll_ready(cx))?;
        self.stream
            .finish()
            .map_err(|_| terminated(Code::H3_REQUEST_CANCELLED))?;
        self.complete = true;
        Poll::Ready(Ok(()))
    }

    fn reset(&mut self, code: u64) {
        let _ = self.stream.reset(quic_code(code));
        self.complete = true;
    }

    fn send_id(&self) -> StreamId {
        self.id
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        // Quinn normally sends FIN on drop. An interrupted response must
        // never look like a successful end of an unknown-length body.
        if !self.complete {
            self.reset(Code::H3_REQUEST_CANCELLED.value());
        }
    }
}

impl RecvStream for RequestIo {
    type Buf = Bytes;

    fn poll_data(
        &mut self,
        cx: &mut Context<'_>,
    ) -> Poll<Result<Option<Bytes>, StreamErrorIncoming>> {
        // The QPACK limit applies after h3 has buffered a complete field
        // section. Bound wire bytes through the initial HEADERS frame too.
        // After validation split() gives the body a separate Input, so
        // large uploads and duplex streams keep their own limits.
        if self.header_remaining == 0 {
            let code = Code::H3_EXCESSIVE_LOAD;
            self.stop_sending(code.value());
            self.reset(code.value());
            return Poll::Ready(Err(terminated(code)));
        }
        let limit = self.header_remaining.min(READ_CHUNK_LIMIT);
        let data = ready!(self.input.poll_chunk(cx, limit))?;
        if let Some(bytes) = &data {
            self.header_remaining = self
                .header_remaining
                .checked_sub(bytes.len())
                .ok_or_else(|| terminated(Code::H3_INTERNAL_ERROR))?;
        }
        Poll::Ready(Ok(data))
    }

    fn stop_sending(&mut self, code: u64) {
        self.input.stop_sending(code);
    }

    fn recv_id(&self) -> StreamId {
        self.input.id
    }
}

impl SendStream<Bytes> for RequestIo {
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), StreamErrorIncoming>> {
        self.output.poll_ready(cx)
    }

    fn send_data<T: Into<WriteBuf<Bytes>>>(&mut self, data: T) -> Result<(), StreamErrorIncoming> {
        self.output.send_data(data)
    }

    fn poll_finish(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), StreamErrorIncoming>> {
        self.output.poll_finish(cx)
    }

    fn reset(&mut self, code: u64) {
        self.output.reset(code);
    }

    fn send_id(&self) -> StreamId {
        self.output.id
    }
}
