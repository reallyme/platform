// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Method, Request, Response, StatusCode, header},
};
use bytes::Bytes;
use h3::{
    error::Code,
    server::{RequestResolver, RequestStream},
};
use http_body_util::BodyExt;
use tokio::time::timeout;
use tower::Service;
use tracing::trace;

use super::super::HEADER_READ_TIMEOUT;
use super::connection::Peer;
use super::incoming_body::{CONNECTION_FIELDS, IncomingBody, declared_length, valid_trailers};
use crate::{runtime::DirectTls, streaming::StreamShutdown};

type SendStream = RequestStream<h3_quinn::SendStream<Bytes>, Bytes>;

fn valid_request(request: &Request<()>) -> bool {
    let headers = request.headers();
    request.method() != Method::CONNECT
        && request.uri().scheme_str() == Some("https")
        && request.uri().authority().is_some()
        && !CONNECTION_FIELDS
            .iter()
            .any(|name| headers.contains_key(*name))
        && headers
            .get_all(header::TE)
            .iter()
            .all(|value| value.as_bytes().eq_ignore_ascii_case(b"trailers"))
}

pub(super) async fn dispatch(
    resolver: RequestResolver<h3_quinn::Connection, Bytes>,
    mut router: Router,
    peer: Peer,
) {
    let Ok(Ok((request, mut stream))) =
        timeout(HEADER_READ_TIMEOUT, resolver.resolve_request()).await
    else {
        trace!("http3_request_headers_failed");
        return;
    };
    let length = declared_length(request.headers());
    let (true, Ok(length)) = (valid_request(&request), length) else {
        stream.stop_sending(Code::H3_MESSAGE_ERROR);
        stream.stop_stream(Code::H3_MESSAGE_ERROR);
        return;
    };
    let (mut send, recv) = stream.split();
    let head = request.method() == Method::HEAD;
    let invalid = Arc::new(AtomicBool::new(false));
    let body = IncomingBody::new(recv, length, peer.max_headers, invalid.clone());
    let mut request = request.map(|()| Body::new(body));
    let extensions = request.extensions_mut();
    extensions.insert(ConnectInfo(peer.address));
    extensions.insert(DirectTls);
    extensions.insert(StreamShutdown(peer.shutdown));
    if let Some(client) = peer.client {
        client.attach(extensions);
    }
    let Ok(response) = router.call(request).await;
    let result = write_response(
        &mut send,
        response,
        head,
        &invalid,
        peer.write_timeout,
        peer.max_headers,
    )
    .await;
    if let Err(reason) = result {
        let code = if invalid.load(Ordering::Acquire) {
            Code::H3_MESSAGE_ERROR
        } else {
            Code::H3_INTERNAL_ERROR
        };
        metrics::counter!("reallyme_http3_responses_interrupted_total").increment(1);
        send.stop_stream(code);
        trace!(?reason, "http3_response_interrupted");
    }
}

#[derive(Debug, thiserror::Error)]
enum WriteErrorReason {
    #[error("HTTP/3 write deadline elapsed")]
    Stalled,
    #[error("HTTP/3 stream closed")]
    Closed,
    #[error("invalid HTTP/3 message")]
    Malformed,
    #[error("response body interrupted")]
    Body,
}

async fn write(
    budget: Duration,
    operation: impl Future<Output = Result<(), h3::error::StreamError>>,
) -> Result<(), WriteErrorReason> {
    timeout(budget, operation)
        .await
        .map_err(|_| WriteErrorReason::Stalled)?
        .map_err(|_| WriteErrorReason::Closed)
}

async fn write_response(
    send: &mut SendStream,
    response: Response<Body>,
    head: bool,
    invalid: &AtomicBool,
    budget: Duration,
    max_headers: usize,
) -> Result<(), WriteErrorReason> {
    let (mut parts, mut body) = response.into_parts();
    if invalid.load(Ordering::Acquire) || parts.status.is_informational() {
        return Err(WriteErrorReason::Malformed);
    }
    for field in CONNECTION_FIELDS {
        parts.headers.remove(field);
    }
    parts.headers.remove(header::TE);
    let no_body = head
        || matches!(
            parts.status,
            StatusCode::NO_CONTENT | StatusCode::NOT_MODIFIED
        );
    if parts.status == StatusCode::NO_CONTENT {
        parts.headers.remove(header::CONTENT_LENGTH);
    }
    let mut remaining = declared_length(&parts.headers).map_err(|_| WriteErrorReason::Malformed)?;
    write(budget, send.send_response(Response::from_parts(parts, ()))).await?;
    if !no_body {
        // Only poll the next application frame after the preceding QUIC
        // write has completed. Quiet subscriptions have their own deadlines.
        while let Some(frame) = body.frame().await {
            if invalid.load(Ordering::Acquire) {
                return Err(WriteErrorReason::Malformed);
            }
            let frame = frame.map_err(|_| WriteErrorReason::Body)?;
            match frame.into_data() {
                Ok(data) => {
                    if let Some(left) = remaining {
                        let bytes =
                            u64::try_from(data.len()).map_err(|_| WriteErrorReason::Malformed)?;
                        remaining =
                            Some(left.checked_sub(bytes).ok_or(WriteErrorReason::Malformed)?);
                    }
                    if !data.is_empty() {
                        write(budget, send.send_data(data)).await?;
                    }
                }
                Err(frame) => {
                    let trailers = frame
                        .into_trailers()
                        .map_err(|_| WriteErrorReason::Malformed)?;
                    if !valid_trailers(&trailers, max_headers) {
                        return Err(WriteErrorReason::Malformed);
                    }
                    write(budget, send.send_trailers(trailers)).await?;
                    break;
                }
            }
        }
        if remaining.is_some_and(|left| left != 0) || invalid.load(Ordering::Acquire) {
            return Err(WriteErrorReason::Malformed);
        }
    }
    write(budget, send.finish()).await
}
