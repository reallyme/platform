// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{net::SocketAddr, time::Duration};

use axum::Router;
use bytes::Bytes;
use futures_util::{StreamExt, stream::FuturesUnordered};
use tokio::{
    task::JoinSet,
    time::{sleep, timeout},
};
use tracing::trace;

use super::super::{BoundedTcpListener, ConnectionServeSettings, HEADER_READ_TIMEOUT};
use super::exchange::{Outcome, dispatch};
use super::request_transport::RequestTransport;
use crate::{runtime::VerifiedClientCertificate, task::ShutdownToken};

// Quinn can retain notification entries after locally reset writes until
// connection teardown. Retire after one stream window of incomplete exchanges
// so that retained state stays bounded independently of connection age.
pub(in crate::runtime::http::serve) const MAX_INTERRUPTED: u16 = super::super::MAX_REQUEST_STREAMS;

#[derive(Clone)]
pub(super) struct Peer {
    pub(super) address: SocketAddr,
    pub(super) client: Option<VerifiedClientCertificate>,
    pub(super) shutdown: ShutdownToken,
    pub(super) write_timeout: Duration,
    pub(super) max_headers: usize,
}

pub(in crate::runtime::http::serve) fn admit(
    incoming: quinn::Incoming,
    listener: &BoundedTcpListener,
    connections: &mut JoinSet<()>,
    router: &Router,
    shutdown: &ShutdownToken,
    settings: &ConnectionServeSettings,
) {
    // Prove return routability before allocating handshake or source slots.
    if !incoming.remote_address_validated() {
        if incoming.may_retry() {
            if incoming.retry().is_err() {
                trace!("http3_retry_failed");
            }
        } else {
            incoming.refuse();
        }
        return;
    }
    let Some(guards) = listener.try_admit(incoming.remote_address()) else {
        metrics::counter!("reallyme_http3_connection_rejections_total").increment(1);
        incoming.refuse();
        return;
    };
    let router = router.clone();
    let mut shutdown = shutdown.clone();
    let settings = settings.clone();
    connections.spawn(async move {
        let _guards = guards;
        let setup = handshake(incoming, &settings, shutdown.clone());
        let (connection, http, peer) = tokio::select! {
            biased;
            _ = shutdown.cancelled() => return,
            result = timeout(HEADER_READ_TIMEOUT, setup) => match result {
                Ok(Some(established)) => established,
                _ => {
                    metrics::counter!("reallyme_http3_handshake_failures_total").increment(1);
                    trace!("http3_handshake_failed");
                    return;
                }
            }
        };
        metrics::counter!("reallyme_http3_connections_opened_total").increment(1);
        serve(connection, http, router, peer, settings).await;
    });
}

type HttpConnection = h3::server::Connection<RequestTransport, Bytes>;

async fn handshake(
    incoming: quinn::Incoming,
    settings: &ConnectionServeSettings,
    shutdown: ShutdownToken,
) -> Option<(quinn::Connection, HttpConnection, Peer)> {
    // Await full handshake completion. No request can execute in 0-RTT.
    let connection = incoming.await.ok()?;
    let negotiated = connection
        .handshake_data()?
        .downcast::<quinn::crypto::rustls::HandshakeData>()
        .ok()?;
    if negotiated.protocol.as_deref() != Some(b"h3") {
        return None;
    }
    let client = if settings.tls.as_ref()?.require_client {
        Some(VerifiedClientCertificate::from_quic(&connection)?)
    } else {
        None
    };
    let peer = Peer {
        address: connection.remote_address(),
        client,
        shutdown,
        write_timeout: settings.write_stall_timeout,
        max_headers: settings.max_headers.checked_sub(1)?,
    };
    let http = h3::server::builder()
        .max_field_section_size(u64::from(settings.max_field_section_bytes))
        .build(RequestTransport::new(
            connection.clone(),
            usize::try_from(settings.max_field_section_bytes).ok()?,
        ))
        .await
        .ok()?;
    Some((connection, http, peer))
}

async fn accept_request(
    http: &mut HttpConnection,
) -> Result<Option<h3::server::RequestResolver<RequestTransport, Bytes>>, h3::error::ConnectionError>
{
    // h3 0.0.9's accept() automatically calls shutdown(0) on peer GOAWAY.
    // A later GOAWAY cannot raise that stream ID. Use the backend API so
    // both drain paths announce the first unprocessed request exactly once.
    let stream = std::future::poll_fn(|cx| http.poll_accept_request_stream(cx)).await?;
    Ok(stream.map(|stream| {
        let buffered = h3::stream::BufRecvStream::new(stream);
        http.create_resolver(h3::frame::FrameStream::new(buffered))
    }))
}

async fn serve(
    connection: quinn::Connection,
    mut http: HttpConnection,
    router: Router,
    peer: Peer,
    settings: ConnectionServeSettings,
) {
    let mut requests = FuturesUnordered::new();
    let mut interruptions = 0_u16;
    let mut shutdown = peer.shutdown.clone();
    let age = sleep(settings.max_connection_age);
    let idle = sleep(HEADER_READ_TIMEOUT.min(settings.idle_timeout));
    tokio::pin!(age, idle);
    let keep_alive = settings.idle_timeout.max(settings.write_stall_timeout);
    loop {
        tokio::select! {
            biased;
            _ = shutdown.cancelled() => break,
            _ = &mut age => break,
            _ = connection.closed() => return,
            // No request remains to drain. Dropping the HTTP/3 connection
            // sends H3_NO_ERROR and returns the listener permit immediately.
            _ = &mut idle, if requests.is_empty() => return,
            outcome = requests.next(), if !requests.is_empty() => {
                if outcome == Some(Outcome::Interrupted) {
                    interruptions = interruptions.saturating_add(1);
                    if interruptions >= MAX_INTERRUPTED {
                        trace!("http3_interruption_limit");
                        break;
                    }
                }
                if requests.is_empty() {
                    idle.as_mut().reset(tokio::time::Instant::now() + keep_alive);
                }
            }
            next = accept_request(&mut http), if requests.len() < usize::from(super::super::MAX_REQUEST_STREAMS) => {
                match next {
                    Ok(Some(resolver)) => {
                        // Resolve headers independently so a slow stream cannot
                        // hold up an unrelated unary RPC on the connection.
                        let Some(delivery) = http.inner.conn.take_delivery() else {
                            trace!("http3_missing_delivery_signal");
                            return;
                        };
                        requests.push(dispatch(resolver, delivery, router.clone(), peer.clone()));
                    }
                    // The peer may have sent GOAWAY while a finished
                    // response still has unacknowledged data.
                    Ok(None) => break,
                    Err(_) => {
                        trace!("http3_connection_ended");
                        return;
                    }
                }
            }
        }
    }
    let drain = async {
        // RFC 9114 §5.2 makes GOAWAY exclusive. h3 counts from the last
        // accepted stream, so zero would invite a retry of an accepted
        // write. We stop accepting before advertising the next stream ID.
        if http.shutdown(1).await.is_err() {
            return;
        }
        // Dispatch includes acknowledgment of the final bytes. Once those
        // are delivered, shutdown does not depend on the peer closing QUIC.
        while requests.next().await.is_some() {}
    };
    if timeout(settings.connection_drain_grace, drain)
        .await
        .is_err()
    {
        trace!("http3_connection_drain_grace_elapsed");
    }
}
