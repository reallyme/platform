// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Native gRPC framing alone cannot distinguish unary and streaming RPCs.
//! Only declared stream methods use the separate subscription pool. Other
//! calls retain their ordinary permit until the body finishes.

use std::sync::Arc;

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
    streams: StreamBudget,
    shutdown: Option<ShutdownToken>,
}

impl GrpcAdmission {
    pub(super) fn new(
        limit: RuntimeConcurrencyLimit,
        streams: StreamLimits,
        shutdown: Option<ShutdownToken>,
    ) -> Self {
        Self {
            ordinary: Arc::new(Semaphore::new(limit.as_usize())),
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
        // A subscription-specific lifetime must not shorten an ordinary RPC.
        // Keep the caller or listener deadline and guard any undeclared feed.
        let permit = Arc::clone(&self.ordinary).try_acquire_owned().ok()?;
        Some(self.streams.ordinary(permit, timeout))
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
