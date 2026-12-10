// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Read only enough of the stream to distinguish HTTP/1 from HTTP/2.

use std::io::{Error, ErrorKind, IoSlice, Result};
use std::pin::Pin;
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, ReadBuf};
use tokio::time::Instant;

const HTTP2_PREFACE: &[u8; 24] = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";

#[derive(Debug, thiserror::Error)]
enum PrefaceErrorReason {
    #[error("connection protocol detection timed out")]
    TimedOut,
    #[error("invalid connection preface length")]
    InvalidLength,
}

impl From<PrefaceErrorReason> for Error {
    fn from(reason: PrefaceErrorReason) -> Self {
        let kind = match reason {
            PrefaceErrorReason::TimedOut => ErrorKind::TimedOut,
            PrefaceErrorReason::InvalidLength => ErrorKind::InvalidData,
        };
        Self::new(kind, reason)
    }
}

/// Hyper Util starts its HTTP/1 timer as soon as it polls the connection.
/// Buffer the bounded prefix before constructing its parser so the detection
/// and HTTP/1 header deadlines stay independent.
pub(crate) async fn read_connection_preface<S: AsyncRead + Unpin>(
    stream: S,
    deadline: Option<Instant>,
) -> Result<PrefacedStream<S>> {
    if let Some(deadline) = deadline {
        tokio::time::timeout_at(deadline, read_preface(stream))
            .await
            .map_err(|_| PrefaceErrorReason::TimedOut)?
    } else {
        read_preface(stream).await
    }
}

async fn read_preface<S: AsyncRead + Unpin>(mut stream: S) -> Result<PrefacedStream<S>> {
    let mut prefix = [0; HTTP2_PREFACE.len()];
    let mut length = 0usize;
    while length < prefix.len() && HTTP2_PREFACE.starts_with(&prefix[..length]) {
        let read = stream.read(&mut prefix[length..]).await?;
        if read == 0 {
            break;
        }
        length = length
            .checked_add(read)
            .filter(|length| *length <= prefix.len())
            .ok_or(PrefaceErrorReason::InvalidLength)?;
    }
    Ok(PrefacedStream {
        stream,
        prefix,
        consumed: 0,
        length,
    })
}

pub(crate) struct PrefacedStream<S> {
    stream: S,
    prefix: [u8; HTTP2_PREFACE.len()],
    consumed: usize,
    length: usize,
}

impl<S: AsyncRead + Unpin> AsyncRead for PrefacedStream<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<Result<()>> {
        let available = self
            .length
            .checked_sub(self.consumed)
            .ok_or(PrefaceErrorReason::InvalidLength)?;
        if available == 0 {
            return Pin::new(&mut self.stream).poll_read(cx, buffer);
        }
        let count = available.min(buffer.remaining());
        let end = self
            .consumed
            .checked_add(count)
            .ok_or(PrefaceErrorReason::InvalidLength)?;
        buffer.put_slice(&self.prefix[self.consumed..end]);
        self.consumed = end;
        Poll::Ready(Ok(()))
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for PrefacedStream<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<Result<usize>> {
        Pin::new(&mut self.stream).poll_write(cx, bytes)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffers: &[IoSlice<'_>],
    ) -> Poll<Result<usize>> {
        Pin::new(&mut self.stream).poll_write_vectored(cx, buffers)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

#[cfg(test)]
#[path = "connection_preface_tests.rs"]
mod tests;
