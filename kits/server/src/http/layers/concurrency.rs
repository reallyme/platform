// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::streaming::{GuardedBody, StreamBudget, StreamEnd, StreamLease, StreamShutdown};
use crate::transport::RequestId;
use axum::body::{Body, Bytes, HttpBody};
use axum::extract::MatchedPath;
use axum::http::Request;
use axum::http::{HeaderMap, header};
use axum::response::{IntoResponse, Response};
use pin_project_lite::pin_project;
use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::Instant;
use tower::{Layer, Service};

use crate::config::HttpServerConfig;
use crate::observability::{
    HttpMethodLabel, HttpRejectionReason, MetricRouteTemplateLabel,
    record_http_request_rejected_for_route_template,
};

use super::super::ids::request_id_from_headers;
use super::super::response::JsonErrorResponse;
use super::listener::listener_name_for_request;
use super::stream_reservation::PendingStream;

include!("../../generated/native/sdk_http_layers_concurrency.rs");

/// Layer that bounds concurrent in-flight HTTP requests.
#[derive(Debug, Clone)]
pub struct HttpConcurrencyLimitLayer {
    semaphore: Arc<Semaphore>,
    streams: StreamBudget,
}

/// Creates middleware that bounds concurrent in-flight HTTP requests.
pub fn concurrency_limit_layer(config: &HttpServerConfig) -> HttpConcurrencyLimitLayer {
    HttpConcurrencyLimitLayer {
        semaphore: Arc::new(Semaphore::new(config.concurrency_limit().as_usize())),
        streams: StreamBudget::new(config.stream_limits()),
    }
}

impl<S> Layer<S> for HttpConcurrencyLimitLayer {
    type Service = HttpConcurrencyLimitService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        HttpConcurrencyLimitService {
            inner,
            semaphore: Arc::clone(&self.semaphore),
            streams: self.streams.clone(),
        }
    }
}

#[derive(Clone)]
pub struct HttpConcurrencyLimitService<S> {
    inner: S,
    semaphore: Arc<Semaphore>,
    streams: StreamBudget,
}

impl<S> Service<Request<Body>> for HttpConcurrencyLimitService<S>
where
    S: Service<Request<Body>, Response = Response, Error = Infallible> + Clone + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = Response;
    type Error = Infallible;
    type Future = HttpConcurrencyLimitResponseFuture<S::Future>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, mut request: Request<Body>) -> Self::Future {
        let request_id = request_id_from_headers(request.headers());
        let method = HttpMethodLabel::from_method(request.method());
        let route_template = request.extensions().get::<MatchedPath>().cloned();
        let listener_name = listener_name_for_request(&request);

        let connect = is_connect_stream(request.headers());
        // Reserve known EventSource requests before a handler attaches
        // to an existing session. POST can still negotiate SSE later.
        let subscription = connect || requests_events(&request);
        let timeout = if connect || request.headers().contains_key("connect-protocol-version") {
            match connect_timeout(request.headers()) {
                Ok(timeout) => timeout,
                Err(error) => {
                    return HttpConcurrencyLimitResponseFuture::ready(
                        error.with_optional_request_id(request_id).into_response(),
                    );
                }
            }
        } else {
            None
        };
        // Content-Type is caller controlled. Every handler must pass
        // ordinary admission even if it claims to speak streaming Connect.
        let request_permit = Arc::clone(&self.semaphore).try_acquire_owned().ok();
        let stream_permit = subscription.then(|| self.streams.try_reserve()).flatten();
        match request_permit {
            Some(permit) if !subscription || stream_permit.is_some() => {
                let shutdown = request
                    .extensions()
                    .get::<StreamShutdown>()
                    .map(|token| token.0.clone());
                let ordinary_deadline = timeout.map(|duration| {
                    let now = Instant::now();
                    now.checked_add(duration).unwrap_or(now)
                });
                let lease = self.streams.lease(permit, timeout, shutdown.clone());
                let pending = (!subscription && request.method() == axum::http::Method::POST)
                    .then(|| PendingStream::new(self.streams.clone(), lease.deadline, shutdown));
                if let Some(slot) = &pending {
                    request.extensions_mut().insert(slot.admission());
                }
                let admission = HttpAdmission {
                    ordinary_deadline,
                    pending,
                    streams: self.streams.clone(),
                    lease,
                    stream_permit,
                    request_id,
                };
                let response_future = self.inner.call(request);
                HttpConcurrencyLimitResponseFuture::inner(response_future, admission)
            }
            _ => {
                let route_template =
                    MetricRouteTemplateLabel::from_matched_path(route_template.as_ref());
                record_http_request_rejected_for_route_template(
                    listener_name,
                    method,
                    &route_template,
                    HttpRejectionReason::ConcurrencyLimit,
                );

                HttpConcurrencyLimitResponseFuture::ready(
                    JsonErrorResponse::service_unavailable()
                        .with_optional_request_id(request_id)
                        .into_response(),
                )
            }
        }
    }
}

pin_project! {
    /// Response future for [`HttpConcurrencyLimitService`].
    pub struct HttpConcurrencyLimitResponseFuture<F> {
        #[pin]
        state: HttpConcurrencyLimitResponseFutureState<F>,
    }
}

pin_project! {
    #[project = HttpConcurrencyLimitResponseFutureStateProj]
    enum HttpConcurrencyLimitResponseFutureState<F> {
        Inner {
            #[pin]
            inner: F,
            admission: Option<HttpAdmission>,
            shutdown: Option<futures_util::future::BoxFuture<'static, ()>>,
            #[pin]
            deadline: Option<tokio::time::Sleep>,
        },
        Ready {
            response: Option<Response>,
        },
    }
}

impl<F> HttpConcurrencyLimitResponseFuture<F> {
    fn inner(inner: F, admission: HttpAdmission) -> Self {
        Self {
            state: HttpConcurrencyLimitResponseFutureState::Inner {
                inner,
                deadline: if admission.stream_permit.is_some() {
                    Some(tokio::time::sleep_until(admission.lease.deadline))
                } else {
                    admission.ordinary_deadline.map(tokio::time::sleep_until)
                },
                shutdown: admission
                    .stream_permit
                    .as_ref()
                    .and_then(|_| admission.lease.shutdown_signal()),
                admission: Some(admission),
            },
        }
    }

    fn ready(response: Response) -> Self {
        Self {
            state: HttpConcurrencyLimitResponseFutureState::Ready {
                response: Some(response),
            },
        }
    }
}

impl<F> Future for HttpConcurrencyLimitResponseFuture<F>
where
    F: Future<Output = Result<Response, Infallible>>,
{
    type Output = Result<Response, Infallible>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match self.project().state.project() {
            HttpConcurrencyLimitResponseFutureStateProj::Inner {
                inner,
                admission,
                shutdown,
                mut deadline,
            } => {
                if shutdown
                    .as_mut()
                    .is_some_and(|wait| wait.as_mut().poll(cx).is_ready())
                {
                    return Poll::Ready(Ok(JsonErrorResponse::service_unavailable()
                        .with_optional_request_id(admission.take().and_then(|a| a.request_id))
                        .into_response()));
                }
                if deadline
                    .as_mut()
                    .as_pin_mut()
                    .is_some_and(|timer| timer.poll(cx).is_ready())
                {
                    return Poll::Ready(Ok(JsonErrorResponse::request_timeout()
                        .with_optional_request_id(admission.take().and_then(|a| a.request_id))
                        .into_response()));
                }
                let Poll::Ready(response) = inner.poll(cx) else {
                    if let Some(active) = admission.as_mut()
                        && active
                            .pending
                            .as_mut()
                            .is_some_and(PendingStream::newly_reserved)
                    {
                        deadline.set(Some(tokio::time::sleep_until(active.lease.deadline)));
                        *shutdown = active.lease.shutdown_signal();
                        // Neither new future has a waker yet.
                        cx.waker().wake_by_ref();
                    }
                    return Poll::Pending;
                };
                let response = response?;
                let Some(admission) = admission.take() else {
                    return Poll::Ready(Ok(
                        JsonErrorResponse::internal_server_error().into_response()
                    ));
                };
                Poll::Ready(Ok(admission.attach(response)))
            }
            HttpConcurrencyLimitResponseFutureStateProj::Ready { response } => {
                let response = match response.take() {
                    Some(response) => response,
                    None => JsonErrorResponse::internal_server_error().into_response(),
                };

                Poll::Ready(Ok(response))
            }
        }
    }
}

struct HttpAdmission {
    ordinary_deadline: Option<Instant>,
    pending: Option<PendingStream>,
    streams: StreamBudget,
    lease: StreamLease,
    stream_permit: Option<tokio::sync::OwnedSemaphorePermit>,
    request_id: Option<RequestId>,
}

impl HttpAdmission {
    fn attach(mut self, response: Response) -> Response {
        if response.body().is_end_stream() {
            return response;
        }
        let streaming = is_connect_stream(response.headers())
            || media_type(response.headers()).eq_ignore_ascii_case("text/event-stream");
        if streaming {
            // SSE is negotiated by the handler. Transfer its request slot
            // before returning headers so a live feed cannot starve probes.
            let Some(permit) = self
                .stream_permit
                .or_else(|| self.pending.and_then(PendingStream::take))
                .or_else(|| self.streams.try_reserve())
            else {
                return JsonErrorResponse::service_unavailable()
                    .with_optional_request_id(self.request_id)
                    .into_response();
            };
            self.lease.replace_permit(permit);
        } else {
            // Content length says nothing about when the producer will be
            // ready. Retain ordinary capacity for delayed fixed-size replies.
            self.lease = self.lease.into_ordinary(self.ordinary_deadline);
        }
        response.map(|body| Body::new(GuardedBody::new(body, self.lease, abort_http_body)))
    }
}

fn abort_http_body(end: StreamEnd) -> Option<Result<http_body::Frame<Bytes>, axum::Error>> {
    // A frame may end in the middle of a Connect envelope. Only the codec
    // can emit an EndStream message safely. Never synthesize successful EOF.
    Some(Err(axum::Error::new(end)))
}

fn requests_events(request: &Request<Body>) -> bool {
    request.method() == axum::http::Method::GET
        && request
            .headers()
            .get_all(header::ACCEPT)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|accept| accept.split(','))
            .filter_map(|item| item.split(';').next())
            .any(|media| media.trim().eq_ignore_ascii_case("text/event-stream"))
}

pub(super) fn is_connect_stream(headers: &HeaderMap) -> bool {
    let media = media_type(headers);
    media.eq_ignore_ascii_case("application/connect+proto")
        || media.eq_ignore_ascii_case("application/connect+json")
}

fn media_type(headers: &HeaderMap) -> &str {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(str::trim)
        .unwrap_or_default()
}

fn connect_timeout(headers: &HeaderMap) -> Result<Option<Duration>, JsonErrorResponse> {
    let mut values = headers.get_all("connect-timeout-ms").iter();
    let Some(first) = values.next() else {
        return Ok(None);
    };
    let millis = first
        .to_str()
        .ok()
        .filter(|s| s.len() <= 10 && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|_| values.next().is_none())
        .ok_or_else(JsonErrorResponse::bad_request)?;
    Ok(Some(Duration::from_millis(millis)))
}
