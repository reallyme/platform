// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::{sync::Arc, time::Duration};

use crate::config::StreamLimits;
use crate::task::ShutdownToken;
use futures_util::future::BoxFuture;
use tokio::{
    sync::{OwnedSemaphorePermit, Semaphore},
    time::Instant,
};

#[derive(Debug, Clone)]
pub(crate) struct StreamBudget {
    limits: StreamLimits,
    capacity: Arc<Semaphore>,
}

impl StreamBudget {
    pub(crate) fn new(limits: StreamLimits) -> Self {
        Self {
            capacity: Arc::new(Semaphore::new(limits.capacity().as_usize())),
            limits,
        }
    }

    pub(crate) fn try_reserve(&self) -> Option<OwnedSemaphorePermit> {
        let permit = Arc::clone(&self.capacity).try_acquire_owned().ok();
        if permit.is_none() {
            metrics::counter!("reallyme_stream_rejections_total").increment(1);
        }
        permit
    }

    #[cfg(feature = "tonic-grpc")]
    pub(crate) fn ordinary(&self, permit: OwnedSemaphorePermit, lifetime: Duration) -> StreamLease {
        let limits = StreamLimits::for_listener(self.limits.capacity());
        StreamLease::new(permit, limits, lifetime, None)
    }

    pub(crate) fn lease(
        &self,
        permit: OwnedSemaphorePermit,
        caller_timeout: Option<Duration>,
        shutdown: Option<ShutdownToken>,
    ) -> StreamLease {
        let duration = caller_timeout.map_or(self.limits.lifetime(), |requested| {
            requested.min(self.limits.lifetime())
        });
        StreamLease::new(permit, self.limits, duration, shutdown)
    }
}

pub(crate) struct StreamLease {
    pub(crate) deadline: Instant,
    pub(super) limits: StreamLimits,
    pub(super) shutdown: Option<ShutdownToken>,
    pub(super) permit: OwnedSemaphorePermit,
}

#[derive(Clone)]
pub(crate) struct StreamShutdown(pub(crate) ShutdownToken);

impl StreamLease {
    pub(crate) fn shutdown_signal(&self) -> Option<BoxFuture<'static, ()>> {
        let mut shutdown = self.shutdown.clone()?;
        Some(Box::pin(async move {
            shutdown.cancelled().await;
        }))
    }

    // Keep ordinary replies under their own deadline and let them drain on
    // graceful shutdown. The ordinary permit stays attached until EOF.
    pub(crate) fn into_ordinary(mut self, deadline: Option<Instant>) -> Self {
        self.limits = StreamLimits::for_listener(self.limits.capacity());
        // The request timeout guards the handler. Once headers are ready,
        // a caller can shorten the server's body budget but cannot extend it.
        let now = Instant::now();
        let maximum = now.checked_add(self.limits.lifetime()).unwrap_or(now);
        self.deadline = deadline.map_or(maximum, |requested| requested.min(maximum));
        self.shutdown = None;
        self
    }

    fn new(
        permit: OwnedSemaphorePermit,
        limits: StreamLimits,
        duration: Duration,
        shutdown: Option<ShutdownToken>,
    ) -> Self {
        let now = Instant::now();
        Self {
            deadline: now.checked_add(duration).unwrap_or(now),
            limits,
            shutdown,
            permit,
        }
    }

    pub(crate) fn replace_permit(&mut self, permit: OwnedSemaphorePermit) {
        self.permit = permit;
    }
}
