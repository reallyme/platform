// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Request-owned terminal admission of a bounded native HTTP response.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::{Extensions, HeaderMap, Method, Request, StatusCode, Version, header};
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use http_body::Body as HttpBody;
use thiserror::Error;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot};
use tokio::time::{Instant, sleep_until};

// A listener sheds guarded work rather than queueing additional authority checks
// behind stalled blocking storage. The admitted response is finite and immutable.
const MAX_ACTIVE_ADMISSIONS: usize = 8;
const MAX_RESPONSE_BODY_BYTES: usize = 4 * 1024 * 1024;
const MAX_RESPONSE_HEADER_BYTES: usize = 16 * 1024;
const MAX_RESPONSE_HEADER_VALUES: usize = 128;

pub(crate) type BeginHttpResponseAdmission =
    Arc<dyn Fn(&mut Request<Body>) -> Option<HttpResponseAdmission> + Send + Sync>;

type ClaimJob = Box<dyn FnOnce(&mut Extensions) -> Option<HttpResponseAdmissionJob> + Send>;

/// One host-owned admission tied to a single native request.
pub struct HttpResponseAdmission(ClaimJob);

impl HttpResponseAdmission {
    /// Claims a request-bound prepared response from the final routed response.
    /// A request rejected by listener policy has no prepared result to claim.
    pub fn new(
        claim: impl FnOnce(&mut Extensions) -> Option<HttpResponseAdmissionJob> + Send + 'static,
    ) -> Self {
        Self(Box::new(claim))
    }
}

type AdmissionFuture = Pin<Box<dyn Future<Output = Option<Response>> + Send>>;

/// A host-owned authorization job whose future is polled by the native request.
pub struct HttpResponseAdmissionJob(Box<dyn FnOnce(HttpResponseWriter) -> AdmissionFuture + Send>);

impl HttpResponseAdmissionJob {
    /// Creates a cancellable job. Invoke `accept` while live authority is held.
    /// The host must place blocking work in its own bounded, managed execution lane.
    /// Return a typed refusal before transfer, or `None` to retain the routed fallback.
    pub fn new<F>(job: impl FnOnce(HttpResponseWriter) -> F + Send + 'static) -> Self
    where
        F: Future<Output = Option<Response>> + Send + 'static,
    {
        Self(Box::new(move |writer| Box::pin(job(writer))))
    }
}

/// The only sender of the complete admitted reply to this Hyper request or stream.
/// A successful transfer commits ownership, even if the peer later cancels delivery.
/// The writer bounds logical body length and retains capacity with the admitted
/// body owner. Shared backing allocations and transport copies have separate lifetimes.
pub struct HttpResponseWriter {
    sender: oneshot::Sender<Response>,
    listener_headers: Arc<HeaderMap>,
    slot: Arc<OwnedSemaphorePermit>,
    deadline: Instant,
}

/// A guarded HTTP reply was rejected before the writer took ownership.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum HttpResponseWriteError {
    /// The request expired or its receiver has been closed.
    #[error("HTTP response admission is closed")]
    Closed,
    /// The selected response is not finite or violates the native response limits.
    #[error("invalid response for HTTP admission")]
    InvalidResponse,
}

impl HttpResponseWriter {
    /// Transfers one bounded response synchronously. Invoke this only inside the
    /// host's live authority check. Hyper owns framing and connection backpressure.
    pub fn accept(self, response: Response<Bytes>) -> Result<(), HttpResponseWriteError> {
        if self.sender.is_closed() || Instant::now() >= self.deadline {
            return Err(HttpResponseWriteError::Closed);
        }
        if response.body().len() > MAX_RESPONSE_BODY_BYTES {
            return Err(HttpResponseWriteError::InvalidResponse);
        }
        let response = response.map(|bytes| {
            Body::from(Bytes::from_owner(AdmittedResponseBytes {
                bytes,
                _slot: self.slot,
            }))
        });
        let response = finish_response(response, &self.listener_headers)?;
        if Instant::now() >= self.deadline {
            return Err(HttpResponseWriteError::Closed);
        }
        self.sender
            .send(response)
            .map_err(|_| HttpResponseWriteError::Closed)
    }
}

// Hyper can outlive the service future while holding body bytes for flow control.
// Retain the admission slot with the body so those private bytes stay bounded.
struct AdmittedResponseBytes {
    bytes: Bytes,
    _slot: Arc<OwnedSemaphorePermit>,
}

impl AsRef<[u8]> for AdmittedResponseBytes {
    fn as_ref(&self) -> &[u8] {
        self.bytes.as_ref()
    }
}

pub(crate) fn add_terminal_response_admission(
    router: Router,
    begin: Option<BeginHttpResponseAdmission>,
    timeout: Duration,
) -> Router {
    let Some(begin) = begin else {
        return router;
    };
    let slots = Arc::new(Semaphore::new(MAX_ACTIVE_ADMISSIONS));
    router.layer(from_fn(move |mut request: Request<Body>, next: Next| {
        let begin = Arc::clone(&begin);
        let slots = Arc::clone(&slots);
        async move {
            let registered = register(&mut request, &begin, slots, timeout);
            let fallback = next.run(request).await;
            match registered {
                Some((admission, slot, deadline)) => {
                    admit(fallback, admission, slot, deadline).await
                }
                None => fallback,
            }
        }
    }))
}

fn register(
    request: &mut Request<Body>,
    begin: &BeginHttpResponseAdmission,
    slots: Arc<Semaphore>,
    timeout: Duration,
) -> Option<(HttpResponseAdmission, OwnedSemaphorePermit, Instant)> {
    if request.method() != Method::POST
        || !matches!(
            request.version(),
            Version::HTTP_11 | Version::HTTP_2 | Version::HTTP_3
        )
        || request.headers().contains_key(header::UPGRADE)
    {
        return None;
    }
    let deadline = Instant::now().checked_add(timeout)?;
    let slot = slots.try_acquire_owned().ok()?;
    Some((begin(request)?, slot, deadline))
}

async fn admit(
    mut fallback: Response,
    admission: HttpResponseAdmission,
    slot: OwnedSemaphorePermit,
    deadline: Instant,
) -> Response {
    // Claim the private extension even when admission can no longer run so
    // the fallback never retains ownership of a prepared response.
    let Some(job) = (admission.0)(fallback.extensions_mut()) else {
        return fallback;
    };
    if Instant::now() >= deadline || !headers_within_limits(fallback.headers()) {
        return fallback;
    }
    let listener_headers = Arc::new(listener_headers(fallback.headers()));
    let (sender, mut receiver) = oneshot::channel();
    let writer = HttpResponseWriter {
        sender,
        listener_headers: Arc::clone(&listener_headers),
        slot: Arc::new(slot),
        deadline,
    };
    let job = (job.0)(writer);
    tokio::pin!(job);
    tokio::select! {
        biased;
        Ok(response) = &mut receiver => response,
        _ = sleep_until(deadline) => {
            // Closing the channel orders timeout against a racing transfer.
            // A reply already owned by this request remains authoritative.
            receiver.close();
            receiver.try_recv().unwrap_or(fallback)
        }
        refusal = &mut job => {
            receiver.close();
            match receiver.try_recv() {
                Ok(accepted) => accepted,
                Err(_) => refusal
                    .and_then(|refusal| finish_response(refusal, &listener_headers).ok())
                    .unwrap_or(fallback),
            }
        }
    }
}

fn finish_response(
    mut response: Response,
    listener_headers: &HeaderMap,
) -> Result<Response, HttpResponseWriteError> {
    let limit = u64::try_from(MAX_RESPONSE_BODY_BYTES)
        .map_err(|_| HttpResponseWriteError::InvalidResponse)?;
    let size = response
        .body()
        .size_hint()
        .exact()
        .filter(|size| *size <= limit)
        .ok_or(HttpResponseWriteError::InvalidResponse)?;
    let status = response.status();
    if status.is_informational()
        || (size != 0
            && matches!(
                status,
                StatusCode::NO_CONTENT | StatusCode::RESET_CONTENT | StatusCode::NOT_MODIFIED
            ))
        || !headers_within_limits(response.headers())
        || response.headers().contains_key(header::CONNECTION)
        || response.headers().contains_key(header::TRANSFER_ENCODING)
        || response.headers().contains_key(header::UPGRADE)
        || response.headers().contains_key(header::TRAILER)
        || response.headers().contains_key("keep-alive")
        || response.headers().contains_key("proxy-connection")
    {
        return Err(HttpResponseWriteError::InvalidResponse);
    }

    let headers = response.headers_mut();
    // Hyper calculates framing for the exact body on the actual connection.
    headers.remove(header::CONTENT_LENGTH);
    for &name in LISTENER_HEADERS {
        if name != header::VARY.as_str() {
            headers.remove(name);
        }
    }
    for (name, value) in listener_headers {
        headers.append(name.clone(), value.clone());
    }
    headers.insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    if !headers_within_limits(headers) {
        return Err(HttpResponseWriteError::InvalidResponse);
    }
    Ok(response)
}

const LISTENER_HEADERS: &[&str] = &[
    "access-control-allow-credentials",
    "access-control-allow-headers",
    "access-control-allow-methods",
    "access-control-allow-origin",
    "access-control-allow-private-network",
    "access-control-expose-headers",
    "access-control-max-age",
    "cache-control",
    "content-security-policy",
    "cross-origin-resource-policy",
    "referrer-policy",
    "vary",
    "x-content-type-options",
    "x-frame-options",
    "x-request-id",
    "x-trace-id",
];

fn listener_headers(headers: &HeaderMap) -> HeaderMap {
    headers
        .iter()
        .filter(|(name, _)| LISTENER_HEADERS.contains(&name.as_str()))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect()
}

fn headers_within_limits(headers: &HeaderMap) -> bool {
    headers.len() <= MAX_RESPONSE_HEADER_VALUES
        && headers
            .iter()
            .try_fold(0usize, |length, (key, value)| {
                length
                    .checked_add(key.as_str().len())?
                    .checked_add(value.as_bytes().len())
                    .filter(|total| *total <= MAX_RESPONSE_HEADER_BYTES)
            })
            .is_some()
}

#[cfg(test)]
#[path = "response_admission_tests.rs"]
mod tests;
