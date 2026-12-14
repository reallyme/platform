// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{io, sync::Arc, time::Duration};

use axum::{
    Router,
    http::{HeaderValue, header},
    middleware::map_response,
    response::Response,
};
use quinn::{Endpoint, ServerConfig, TransportConfig, crypto::rustls::QuicServerConfig};
use tokio::net::TcpListener;

use super::super::{HttpServePolicy, MAX_REQUEST_STREAMS};
use crate::runtime::{
    HttpServerSpec, RuntimeListenerCompositionErrorReason, ServerRuntimeError,
    ServerRuntimeTransport, error::RuntimeListenerBindErrorReason,
};

// Control and the two QPACK directions are the only peer-initiated
// unidirectional streams needed by this HTTP/3 profile.
const CONTROL_STREAMS: u32 = 3;
const STREAM_WINDOW: u32 = 256 * 1024;
const CONNECTION_WINDOW: u32 = 2 * 1024 * 1024;
const MAX_PENDING: usize = 256;
const PENDING_BYTES: u64 = 64 * 1024;
const TOTAL_PENDING_BYTES: u64 = 2 * 1024 * 1024;
const LIVENESS_INTERVALS: u32 = 3;
const KEEP_ALIVE: Duration = Duration::from_secs(15);

pub(in crate::runtime::http::serve) struct QuicListener {
    pub(in crate::runtime::http::serve) endpoint: Endpoint,
    advertisement: HeaderValue,
}

fn invalid_tls() -> ServerRuntimeError {
    ServerRuntimeError::ListenerComposition {
        reason: RuntimeListenerCompositionErrorReason::UnenforcedAuthPolicy,
    }
}

impl HttpServePolicy {
    // Complete both binds before signaling readiness. In particular, a UDP
    // collision must not leave an apparently healthy TCP-only deployment.
    pub(crate) fn bind_http3(
        self,
        tcp: &TcpListener,
        spec: &HttpServerSpec,
    ) -> Result<Self, ServerRuntimeError> {
        self.bind_http3_with(tcp, spec, Endpoint::server)
    }

    pub(in crate::runtime::http::serve) fn bind_http3_with(
        mut self,
        tcp: &TcpListener,
        spec: &HttpServerSpec,
        bind: impl FnOnce(ServerConfig, std::net::SocketAddr) -> io::Result<Endpoint>,
    ) -> Result<Self, ServerRuntimeError> {
        if !spec.config().http3().enabled() {
            return Ok(self);
        }
        let bind_error = |error: io::Error| ServerRuntimeError::ListenerBind {
            transport: ServerRuntimeTransport::Http,
            bind_address: spec.config().bind_address().as_socket_addr(),
            reason: RuntimeListenerBindErrorReason::from_io_error_kind(error.kind()),
        };
        let address = tcp.local_addr().map_err(bind_error)?;
        let mut tls = self
            .tls
            .as_ref()
            .ok_or_else(invalid_tls)?
            .config
            .as_ref()
            .clone();
        tls.alpn_protocols = vec![b"h3".to_vec()];
        let crypto = QuicServerConfig::try_from(tls).map_err(|_| invalid_tls())?;
        let mut config = ServerConfig::with_crypto(Arc::new(crypto));
        // Pin the address used for per-source admission and request metadata.
        config
            .migration(false)
            .max_incoming(self.connection_limits.max_live().min(MAX_PENDING))
            .incoming_buffer_size(PENDING_BYTES)
            .incoming_buffer_size_total(TOTAL_PENDING_BYTES)
            .transport_config(Arc::new(self.quic_transport().map_err(bind_error)?));
        let advertisement = HeaderValue::from_str(&format!("h3=\":{}\"; ma=300", address.port()))
            .map_err(|_| bind_error(io::ErrorKind::InvalidInput.into()))?;
        let endpoint = bind(config, address).map_err(bind_error)?;
        self.quic = Some(QuicListener {
            endpoint,
            advertisement,
        });
        tracing::debug!(
            listener_name = self.listener_name.as_str(),
            "http3_listener_bound"
        );
        Ok(self)
    }

    fn quic_transport(&self) -> io::Result<TransportConfig> {
        // QUIC's idle setting is a packet-level liveness timeout. The
        // connection loop applies the host's keep-alive deadline separately
        // when there are no active HTTP requests. Allow a missed probe.
        let idle = self
            .idle_timeout
            .max(KEEP_ALIVE.saturating_mul(LIVENESS_INTERVALS))
            .try_into()
            .map_err(|_| io::ErrorKind::InvalidInput)?;
        let mut transport = TransportConfig::default();
        transport
            .max_concurrent_bidi_streams(MAX_REQUEST_STREAMS.into())
            .max_concurrent_uni_streams(CONTROL_STREAMS.into())
            .max_idle_timeout(Some(idle))
            .keep_alive_interval(Some(KEEP_ALIVE))
            .stream_receive_window(STREAM_WINDOW.into())
            .receive_window(CONNECTION_WINDOW.into())
            .send_window(u64::from(CONNECTION_WINDOW))
            .datagram_receive_buffer_size(None)
            .datagram_send_buffer_size(0);
        Ok(transport)
    }
}

pub(in crate::runtime::http::serve) fn advertise(
    listener: Option<&QuicListener>,
    router: Router,
) -> Router {
    let Some(listener) = listener else {
        return router;
    };
    let value = listener.advertisement.clone();
    router.layer(map_response(move |mut response: Response| {
        let value = value.clone();
        async move {
            let headers = response.headers_mut();
            if !headers.contains_key(header::ALT_SVC)
                && headers.try_insert(header::ALT_SVC, value).is_err()
            {
                tracing::trace!("http3_advertisement_omitted");
            }
            response
        }
    }))
}
