// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll, ready},
};

use axum::http::{HeaderMap, header};
use bytes::{Buf, Bytes};
use h3::{error::Code, server::RequestStream};
use http_body::{Body, Frame};

pub(super) const CONNECTION_FIELDS: [&str; 5] = [
    "connection",
    "keep-alive",
    "proxy-connection",
    "transfer-encoding",
    "upgrade",
];

#[derive(Debug, thiserror::Error)]
pub(super) enum BodyErrorReason {
    #[error("invalid HTTP/3 message")]
    Malformed,
    #[error("HTTP/3 input interrupted")]
    Interrupted,
}

pub(super) fn declared_length(headers: &HeaderMap) -> Result<Option<u64>, BodyErrorReason> {
    let mut values = headers.get_all(header::CONTENT_LENGTH).iter();
    let Some(value) = values.next() else {
        return Ok(None);
    };
    if values.next().is_some() || !value.as_bytes().iter().all(u8::is_ascii_digit) {
        return Err(BodyErrorReason::Malformed);
    }
    value
        .to_str()
        .ok()
        .and_then(|value| value.parse().ok())
        .map(Some)
        .ok_or(BodyErrorReason::Malformed)
}

pub(super) fn valid_field_values(headers: &HeaderMap) -> bool {
    // HTTP/3 has no delimiter whitespace. A downstream HTTP/1 hop could
    // otherwise interpret a different value after trimming the field.
    headers.values().all(|value| {
        let bytes = value.as_bytes();
        !matches!(bytes.first(), Some(b' ' | b'\t')) && !matches!(bytes.last(), Some(b' ' | b'\t'))
    })
}

pub(super) fn valid_trailers(headers: &HeaderMap, max_headers: usize) -> bool {
    headers.len() <= max_headers
        && !CONNECTION_FIELDS
            .iter()
            .any(|name| headers.contains_key(*name))
        && valid_field_values(headers)
        // Routing, authentication and payload interpretation are settled
        // before the body is read. Trailers cannot revise those decisions.
        && headers.keys().all(|name| {
            let name = name.as_str();
            !name.starts_with("x-forwarded-")
                && !matches!(
                    name,
                    "authorization" | "proxy-authorization" | "cookie" | "set-cookie"
                    | "www-authenticate" | "proxy-authenticate" | "forwarded" | "x-real-ip"
                    | "x-internal-caller" | "x-request-id" | "x-trace-id" | "content-type"
                    | "content-encoding" | "content-range" | "content-length" | "host"
                    | "te" | "trailer" | "origin" | "expect"
                )
        })
}

type Receive = RequestStream<super::request_transport::Input, Bytes>;

pub(super) struct IncomingBody {
    stream: Receive,
    remaining: Option<u64>,
    max_headers: usize,
    data_done: bool,
    finished: bool,
    invalid: Arc<AtomicBool>,
}

impl IncomingBody {
    pub(super) fn new(
        stream: Receive,
        remaining: Option<u64>,
        max_headers: usize,
        invalid: Arc<AtomicBool>,
    ) -> Self {
        Self {
            stream,
            remaining,
            max_headers,
            data_done: false,
            finished: false,
            invalid,
        }
    }

    fn consume(&mut self, bytes: usize) -> Result<(), BodyErrorReason> {
        if let Some(remaining) = self.remaining {
            let size = u64::try_from(bytes).map_err(|_| BodyErrorReason::Malformed)?;
            self.remaining = Some(
                remaining
                    .checked_sub(size)
                    .ok_or(BodyErrorReason::Malformed)?,
            );
        }
        Ok(())
    }

    fn poll_next(
        &mut self,
        cx: &mut Context<'_>,
    ) -> Poll<Result<Option<Frame<Bytes>>, BodyErrorReason>> {
        if !self.data_done {
            let chunk = match ready!(self.stream.poll_recv_data(cx)) {
                Ok(Some(mut buf)) => Some(buf.copy_to_bytes(buf.remaining())),
                Ok(None) => None,
                Err(_) => return Poll::Ready(Err(BodyErrorReason::Interrupted)),
            };
            if let Some(bytes) = chunk {
                self.consume(bytes.len())?;
                return Poll::Ready(Ok(Some(Frame::data(bytes))));
            }
            if self.remaining.is_some_and(|bytes| bytes != 0) {
                return Poll::Ready(Err(BodyErrorReason::Malformed));
            }
            self.data_done = true;
        }
        let trailers =
            ready!(self.stream.poll_recv_trailers(cx)).map_err(|_| BodyErrorReason::Interrupted)?;
        if trailers
            .as_ref()
            .is_some_and(|map| !valid_trailers(map, self.max_headers))
        {
            return Poll::Ready(Err(BodyErrorReason::Malformed));
        }
        self.finished = true;
        Poll::Ready(Ok(trailers.map(Frame::trailers)))
    }
}

impl Body for IncomingBody {
    type Data = Bytes;
    type Error = BodyErrorReason;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Self::Error>>> {
        if self.finished {
            return Poll::Ready(None);
        }
        match ready!(self.poll_next(cx)) {
            Ok(frame) => Poll::Ready(frame.map(Ok)),
            Err(reason) => {
                self.finished = true;
                // A handler may convert a failed read to a normal response.
                // The sending half must still terminate a malformed stream.
                self.invalid.store(true, Ordering::Release);
                self.stream.stop_sending(Code::H3_MESSAGE_ERROR);
                Poll::Ready(Some(Err(reason)))
            }
        }
    }

    fn is_end_stream(&self) -> bool {
        self.finished
    }
}
