// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Pre-admission for HTTP POST handlers that can negotiate a streamed reply.

use std::sync::{Arc, Mutex, Weak};
use tokio::{sync::OwnedSemaphorePermit, time::Instant};

use crate::streaming::StreamBudget;
use crate::task::ShutdownToken;

/// Request extension installed by the concurrency layer on POSTs whose
/// response transport is selected by the application. Streaming Connect
/// already has a reservation before dispatch.
///
/// Call `try_reserve` before invoking a tool or making an irreversible change
/// if the reply may use SSE. The layer transfers the reservation to the body
/// or releases it automatically for a non-streaming reply.
#[derive(Clone)]
pub struct HttpStreamAdmission(Weak<Reservation>);

/// Reasons a handler cannot proceed with a streamed response.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum HttpStreamAdmissionErrorReason {
    /// All listener stream slots are occupied.
    #[error("stream capacity exhausted")]
    Busy,
    /// The request has finished or was cancelled.
    #[error("stream admission closed")]
    Closed,
}

struct Reservation {
    budget: StreamBudget,
    deadline: Instant,
    shutdown: Option<ShutdownToken>,
    slot: Mutex<Option<OwnedSemaphorePermit>>,
}

// Only the request future owns a strong reference. An adapter may retain
// request extensions in session state long after the exchange is over.
pub(super) struct PendingStream {
    reservation: Arc<Reservation>,
    armed: bool,
}

impl PendingStream {
    pub(super) fn new(
        budget: StreamBudget,
        deadline: Instant,
        shutdown: Option<ShutdownToken>,
    ) -> Self {
        Self {
            reservation: Arc::new(Reservation {
                budget,
                deadline,
                shutdown,
                slot: Mutex::new(None),
            }),
            armed: false,
        }
    }

    pub(super) fn admission(&self) -> HttpStreamAdmission {
        HttpStreamAdmission(Arc::downgrade(&self.reservation))
    }

    pub(super) fn take(self) -> Option<OwnedSemaphorePermit> {
        self.reservation.slot.lock().ok()?.take()
    }

    // Request inspection and negotiation run inside the service future.
    // Arm the stream deadline on the first pending poll after reservation.
    pub(super) fn newly_reserved(&mut self) -> bool {
        if self.armed {
            return false;
        }
        self.armed = self
            .reservation
            .slot
            .lock()
            .is_ok_and(|slot| slot.is_some());
        self.armed
    }
}

impl HttpStreamAdmission {
    /// Reserve once for this request without waiting for another stream.
    /// Repeated checks on the same request share a single slot.
    pub fn try_reserve(&self) -> Result<(), HttpStreamAdmissionErrorReason> {
        let reservation = self
            .0
            .upgrade()
            .ok_or(HttpStreamAdmissionErrorReason::Closed)?;
        if Instant::now() >= reservation.deadline
            || reservation
                .shutdown
                .as_ref()
                .is_some_and(ShutdownToken::is_shutdown_requested)
        {
            return Err(HttpStreamAdmissionErrorReason::Closed);
        }
        let mut slot = reservation
            .slot
            .lock()
            .map_err(|_| HttpStreamAdmissionErrorReason::Closed)?;
        if slot.is_none() {
            let permit = reservation
                .budget
                .try_reserve()
                .ok_or(HttpStreamAdmissionErrorReason::Busy)?;
            *slot = Some(permit);
        }
        Ok(())
    }
}
