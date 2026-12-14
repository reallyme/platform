// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Native gRPC framing alone cannot distinguish unary and streaming RPCs.
//! Only declared stream methods use the separate subscription pool. Other
//! calls retain their ordinary permit until the body finishes.

use std::{sync::Arc, time::Duration};

use axum::body::Bytes;
use http_body::{Body, Frame};
use tokio::sync::Semaphore;
use tonic::{
    Status,
    body::Body as TonicBody,
    codegen::http::{HeaderMap, HeaderValue, Response},
};

use super::GrpcTimeout;
use crate::config::{RuntimeConcurrencyLimit, StreamLimits};
use crate::streaming::{GuardedBody, StreamBudget, StreamEnd, StreamLease};
use crate::task::ShutdownToken;

#[derive(Clone)]
pub(super) struct GrpcAdmission {
    ordinary: Arc<Semaphore>,
    ordinary_lifetime: Duration,
    streams: StreamBudget,
    shutdown: Option<ShutdownToken>,
}

impl GrpcAdmission {
    pub(super) fn new(
        limit: RuntimeConcurrencyLimit,
        streams: StreamLimits,
        maximum: Option<GrpcTimeout>,
        shutdown: Option<ShutdownToken>,
    ) -> Self {
        Self {
            ordinary: Arc::new(Semaphore::new(limit.as_usize())),
            ordinary_lifetime: maximum.map_or_else(
                || StreamLimits::for_listener(limit).lifetime(),
                GrpcTimeout::as_duration,
            ),
            streams: StreamBudget::new(streams),
            shutdown,
        }
    }

    pub(super) fn admit(
        &self,
        streaming: bool,
        timeout: Option<GrpcTimeout>,
    ) -> Option<StreamLease> {
        let timeout = timeout.map(|value| value.as_duration());
        if streaming {
            let permit = self.streams.try_reserve()?;
            return Some(self.streams.lease(permit, timeout, self.shutdown.clone()));
        }
        // Only the host can raise the ordinary RPC lifetime. Keep this
        // independent of the subscription budget, even on a shared listener.
        let permit = Arc::clone(&self.ordinary).try_acquire_owned().ok()?;
        let maximum = self.ordinary_lifetime;
        let lifetime = timeout.map_or(maximum, |requested| requested.min(maximum));
        Some(self.streams.ordinary(permit, lifetime))
    }
}

pub(super) fn attach(response: Response<TonicBody>, lease: StreamLease) -> Response<TonicBody> {
    if response.body().is_end_stream() {
        return response;
    }
    response.map(|body| TonicBody::new(GuardedBody::new(body, lease, terminal_status)))
}

fn terminal_status(end: StreamEnd) -> Option<Result<Frame<Bytes>, Status>> {
    let status = match end {
        StreamEnd::Deadline | StreamEnd::Idle | StreamEnd::Stalled => "4",
        StreamEnd::Shutdown => "14",
        StreamEnd::Internal => "13",
    };
    let mut trailers = HeaderMap::new();
    trailers.insert("grpc-status", HeaderValue::from_static(status));
    Some(Ok(Frame::trailers(trailers)))
}

#[cfg(test)]
#[path = "stream_admission_tests.rs"]
mod tests;
