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
use super::exchange::dispatch;
use crate::{runtime::VerifiedClientCertificate, task::ShutdownToken};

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

type HttpConnection = h3::server::Connection<h3_quinn::Connection, Bytes>;

async fn handshake(
    incoming: quinn::Incoming,
    settings: &ConnectionServeSettings,
    shutdown: ShutdownToken,
) -> Option<(quinn::Connection, HttpConnection, Peer)> {
    // Await full handshake completion. No request can execute in 0-RTT.
    let connection = incoming.await.ok()?;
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
        .build(h3_quinn::Connection::new(connection.clone()))
        .await
        .ok()?;
    Some((connection, http, peer))
}

async fn serve(
    connection: quinn::Connection,
    mut http: HttpConnection,
    router: Router,
    peer: Peer,
    settings: ConnectionServeSettings,
) {
    let mut requests = FuturesUnordered::new();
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
            _ = requests.next(), if !requests.is_empty() => {
                if requests.is_empty() {
                    idle.as_mut().reset(tokio::time::Instant::now() + keep_alive);
                }
            }
            next = http.accept(), if requests.len() < usize::from(super::super::MAX_REQUEST_STREAMS) => {
                match next {
                    Ok(Some(resolver)) => {
                        // Resolve headers independently so a slow stream cannot
                        // hold up an unrelated unary RPC on the connection.
                        requests.push(dispatch(resolver, router.clone(), peer.clone()));
                    }
                    Ok(None) => return,
                    Err(_) => {
                        trace!("http3_connection_ended");
                        return;
                    }
                }
            }
        }
    }
    let drain = async {
        if http.shutdown(0).await.is_err() {
            return;
        }
        while requests.next().await.is_some() {}
        // Quinn finish queues a FIN. Keep the endpoint alive while the peer
        // receives the last bytes and responds to GOAWAY.
        connection.closed().await;
    };
    if timeout(settings.connection_drain_grace, drain)
        .await
        .is_err()
    {
        trace!("http3_connection_drain_grace_elapsed");
    }
}
