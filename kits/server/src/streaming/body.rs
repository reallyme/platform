// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Backpressure can prevent Hyper polling a body indefinitely. A body-owned
//! timer can retire the producer even when the peer has stopped reading.

use std::{
    pin::Pin,
    sync::{Arc, Mutex, MutexGuard, Weak},
    task::{Context, Poll},
};

use axum::body::Bytes;
use http_body::{Body, Frame, SizeHint};
use tokio::{
    sync::{Notify, OwnedSemaphorePermit},
    task::JoinSet,
    time::{Instant, sleep_until},
};

use super::StreamLease;
use crate::{config::StreamLimits, task::ShutdownToken};

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub(crate) enum StreamEnd {
    #[error("stream deadline exceeded")]
    Deadline,
    #[error("stream idle")]
    Idle,
    #[error("stream stalled")]
    Stalled,
    #[error("server draining")]
    Shutdown,
    #[error("stream supervision failed")]
    Internal,
}

struct Producer<B> {
    body: Pin<Box<B>>,
    _permit: OwnedSemaphorePermit,
}

impl<B> Drop for Producer<B> {
    fn drop(&mut self) {
        metrics::gauge!("reallyme_active_response_streams").decrement(1.0);
    }
}

struct State<B> {
    producer: Option<Producer<B>>,
    limits: StreamLimits,
    deadline: Instant,
    phase_started: Instant,
    awaiting_demand: bool,
    shutdown: Option<ShutdownToken>,
}

impl<B> State<B> {
    fn next_deadline(&self) -> (Instant, StreamEnd) {
        let (duration, reason) = if self.awaiting_demand {
            (self.limits.stall(), StreamEnd::Stalled)
        } else {
            (self.limits.idle(), StreamEnd::Idle)
        };
        match self.phase_started.checked_add(duration) {
            Some(at) if at < self.deadline => (at, reason),
            _ => (self.deadline, StreamEnd::Deadline),
        }
    }

    fn expired(&self) -> Option<StreamEnd> {
        if self
            .shutdown
            .as_ref()
            .is_some_and(ShutdownToken::is_shutdown_requested)
        {
            return Some(StreamEnd::Shutdown);
        }
        let (deadline, reason) = self.next_deadline();
        (Instant::now() >= deadline).then_some(reason)
    }
}

type Output<E> = Option<Result<Frame<Bytes>, E>>;

pub(crate) struct GuardedBody<B: Body> {
    state: Arc<Mutex<State<B>>>,
    changed: Arc<Notify>,
    timer: JoinSet<StreamEnd>,
    terminal: fn(StreamEnd) -> Output<B::Error>,
    done: bool,
}

fn lock<B>(state: &Mutex<State<B>>) -> MutexGuard<'_, State<B>> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl<B: Body + Send + 'static> GuardedBody<B> {
    pub(crate) fn new(
        body: B,
        lease: StreamLease,
        terminal: fn(StreamEnd) -> Output<B::Error>,
    ) -> Self {
        let state = Arc::new(Mutex::new(State {
            producer: Some(Producer {
                body: Box::pin(body),
                _permit: lease.permit,
            }),
            limits: lease.limits,
            phase_started: Instant::now(),
            deadline: lease.deadline,
            awaiting_demand: true,
            shutdown: lease.shutdown.clone(),
        }));
        metrics::gauge!("reallyme_active_response_streams").increment(1.0);
        let changed = Arc::new(Notify::new());
        // Exactly one watchdog per admitted body. Dropping the JoinSet aborts
        // it, and the weak reference never keeps the producer alive at rest.
        let mut timer = JoinSet::new();
        timer.spawn(supervise(
            Arc::downgrade(&state),
            Arc::clone(&changed),
            lease.shutdown,
        ));
        Self {
            state,
            changed,
            timer,
            terminal,
            done: false,
        }
    }
}

fn terminate<B>(producer: Option<Producer<B>>, reason: StreamEnd) {
    // Count forced terminations even if there is no downstream reader left
    // to observe the terminal frame. Only one task can take the producer.
    if producer.is_some() {
        let label = match reason {
            StreamEnd::Deadline => "deadline",
            StreamEnd::Idle => "idle",
            StreamEnd::Stalled => "stalled",
            StreamEnd::Shutdown => "shutdown",
            StreamEnd::Internal => "internal",
        };
        metrics::counter!("reallyme_stream_terminations_total", "reason" => label).increment(1);
    }
}

async fn supervise<B>(
    weak: Weak<Mutex<State<B>>>,
    changed: Arc<Notify>,
    shutdown: Option<ShutdownToken>,
) -> StreamEnd {
    let cancelled = async move {
        match shutdown {
            Some(mut shutdown) => {
                shutdown.cancelled().await;
            }
            None => std::future::pending().await,
        }
    };
    tokio::pin!(cancelled);
    loop {
        let deadline = {
            let Some(shared) = weak.upgrade() else {
                return StreamEnd::Shutdown;
            };
            let mut state = lock(&shared);
            if let Some(reason) = state.expired() {
                let producer = state.producer.take();
                drop(state);
                terminate(producer, reason);
                return reason;
            }
            state.next_deadline().0
        };
        tokio::select! {
            biased;
            () = &mut cancelled => {
                if let Some(shared) = weak.upgrade() {
                    let producer = lock(&shared).producer.take();
                    terminate(producer, StreamEnd::Shutdown);
                }
                return StreamEnd::Shutdown;
            }
            () = sleep_until(deadline) => {}
            () = changed.notified() => {}
        }
    }
}

impl<B: Body<Data = Bytes> + Send + 'static> Body for GuardedBody<B> {
    type Data = Bytes;
    type Error = B::Error;

    fn poll_frame(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Output<B::Error>> {
        if self.done {
            return Poll::Ready(None);
        }
        // Register the consumer waker before looking at shared state. A timer
        // that takes the producer concurrently will wake this poll on exit.
        let reason = match self.timer.poll_join_next(cx) {
            Poll::Ready(Some(Ok(reason))) => Some(reason),
            Poll::Ready(_) => Some(StreamEnd::Internal),
            Poll::Pending => None,
        };
        let mut state = lock(&self.state);
        if let Some(reason) = reason.or_else(|| state.expired()) {
            let producer = state.producer.take();
            drop(state);
            terminate(producer, reason);
            self.done = true;
            self.timer.abort_all();
            return Poll::Ready((self.terminal)(reason));
        }
        let Some(producer) = &mut state.producer else {
            return Poll::Pending;
        };
        let frame = producer.body.as_mut().poll_frame(cx);
        let finished = match &frame {
            Poll::Ready(Some(Ok(frame))) => frame.is_trailers() || producer.body.is_end_stream(),
            Poll::Ready(_) => true,
            Poll::Pending => false,
        };
        if finished {
            let producer = state.producer.take();
            drop(state);
            drop(producer);
            self.done = true;
            self.timer.abort_all();
        } else {
            let delivered = matches!(&frame, Poll::Ready(Some(Ok(f)))
                if f.data_ref().is_some_and(|data| !data.is_empty()));
            // Silence begins when the reader asks for another frame. Time
            // spent waiting for that demand counts only against the stall
            // budget. Empty frames cannot keep an idle producer alive.
            if delivered || state.awaiting_demand {
                state.phase_started = Instant::now();
            }
            if state.awaiting_demand != delivered {
                state.awaiting_demand = delivered;
                self.changed.notify_one();
            }
        }
        frame
    }

    fn is_end_stream(&self) -> bool {
        self.done
    }

    fn size_hint(&self) -> SizeHint {
        lock(&self.state)
            .producer
            .as_ref()
            .map(|producer| producer.body.size_hint())
            .unwrap_or_default()
    }
}
