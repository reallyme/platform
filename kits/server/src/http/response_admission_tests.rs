// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::{HeaderValue, Request, StatusCode, Version, header};
use axum::response::Response;
use axum::routing::{get, post};
use tokio::sync::{Notify, Semaphore, oneshot};
use tokio::time::timeout;
use tower::ServiceExt;

use super::{
    BeginHttpResponseAdmission, HttpResponseAdmission, HttpResponseAdmissionJob,
    HttpResponseWriteError, HttpResponseWriter, MAX_ACTIVE_ADMISSIONS, MAX_RESPONSE_BODY_BYTES,
    add_terminal_response_admission,
};

const DEADLINE: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RequestToken(u64);

fn reply(status: StatusCode, body: &'static str) -> Response {
    let mut reply = Response::new(Body::from(body));
    *reply.status_mut() = status;
    reply.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    reply
}

async fn fallback(request: Request<Body>) -> Response {
    let mut response = reply(StatusCode::SERVICE_UNAVAILABLE, "safe fallback");
    let headers = response.headers_mut();
    headers.insert("x-request-id", HeaderValue::from_static("listener-request"));
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("https://local.test"),
    );
    headers.insert(header::VARY, HeaderValue::from_static("origin"));
    if let Some(token) = request.extensions().get::<RequestToken>() {
        response.extensions_mut().insert(*token);
    }
    response
}

fn router() -> Router {
    Router::new().route("/", post(fallback).get(fallback))
}

fn http_request(method: &str, version: Version) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri("/")
        .version(version)
        .body(Body::empty())
        .expect("request")
}

fn admission<F>(
    job: impl Fn(HttpResponseWriter) -> F + Sync + Send + 'static,
) -> BeginHttpResponseAdmission
where
    F: Future<Output = Option<Response>> + Send + 'static,
{
    let job = Arc::new(job);
    Arc::new(move |request: &mut Request<Body>| {
        request.extensions_mut().insert(RequestToken(7));
        let job = Arc::clone(&job);
        Some(HttpResponseAdmission::new(move |extensions| {
            (extensions.remove::<RequestToken>() == Some(RequestToken(7)))
                .then(|| HttpResponseAdmissionJob::new(move |writer| job(writer)))
        }))
    })
}

#[tokio::test]
async fn acceptance_preserves_protocol_status_body_and_listener_headers() {
    let begin = admission(|writer| async move {
        let mut response = Response::new(Bytes::from_static(b"immutable accepted reply"));
        response
            .headers_mut()
            .insert("x-request-id", HeaderValue::from_static("application-id"));
        response
            .headers_mut()
            .insert(header::VARY, HeaderValue::from_static("accept"));
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/proto"),
        );
        writer.accept(response).expect("transfer");
        // A committed reply wins even when a buggy adapter returns a refusal afterward.
        Some(reply(StatusCode::FORBIDDEN, "late refusal"))
    });
    let router = add_terminal_response_admission(router(), Some(begin), DEADLINE);
    for version in [Version::HTTP_11, Version::HTTP_2] {
        let response = router
            .clone()
            .oneshot(http_request("POST", version))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let headers = response.headers();
        assert_eq!(headers["x-request-id"], "listener-request");
        assert_eq!(headers[header::CACHE_CONTROL], "no-store");
        assert_eq!(
            headers[header::ACCESS_CONTROL_ALLOW_ORIGIN],
            "https://local.test"
        );
        assert_eq!(headers[header::CONTENT_TYPE], "application/proto");
        assert_eq!(
            headers.get_all(header::VARY).iter().collect::<Vec<_>>(),
            &["accept", "origin"]
        );
        assert_eq!(
            to_bytes(response.into_body(), 128).await.expect("body"),
            "immutable accepted reply"
        );
    }
}

#[tokio::test]
async fn denial_keeps_typed_response_and_listener_metadata() {
    let begin = admission(|_| async { Some(reply(StatusCode::FORBIDDEN, "protocol denial")) });
    let router = add_terminal_response_admission(router(), Some(begin), DEADLINE);
    let response = router
        .oneshot(http_request("POST", Version::HTTP_2))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(response.headers()["x-request-id"], "listener-request");
    assert_eq!(
        to_bytes(response.into_body(), 64).await.expect("body"),
        "protocol denial"
    );
}

#[tokio::test]
async fn guarded_work_is_skipped_for_unsupported_requests_and_policy_rejections() {
    let calls = Arc::new(AtomicUsize::new(0));
    let job_calls = Arc::clone(&calls);
    let begin = admission(move |_| {
        let job_calls = Arc::clone(&job_calls);
        async move {
            job_calls.fetch_add(1, Ordering::Relaxed);
            None
        }
    });
    let router = add_terminal_response_admission(
        router().route("/policy", get(|| async { StatusCode::FORBIDDEN })),
        Some(begin),
        DEADLINE,
    );
    assert_eq!(
        router
            .clone()
            .oneshot(http_request("GET", Version::HTTP_11))
            .await
            .expect("response")
            .status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(
        router
            .clone()
            .oneshot(http_request("POST", Version::HTTP_10))
            .await
            .expect("response")
            .status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    let request = Request::post("/policy")
        .body(Body::empty())
        .expect("request");
    assert_eq!(
        router.oneshot(request).await.expect("response").status(),
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(calls.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn rejected_response_cannot_take_ownership() {
    let begin = admission(|writer| async move {
        let oversized = Bytes::from(vec![0; MAX_RESPONSE_BODY_BYTES + 1]);
        assert_eq!(
            writer.accept(Response::new(oversized)),
            Err(HttpResponseWriteError::InvalidResponse)
        );
        None
    });
    let router = add_terminal_response_admission(router(), Some(begin), DEADLINE);
    let response = router
        .oneshot(http_request("POST", Version::HTTP_11))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        to_bytes(response.into_body(), 64).await.expect("body"),
        "safe fallback"
    );
}

#[tokio::test]
async fn cancelled_request_rejects_a_late_transfer() {
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let (outcome, observed) = oneshot::channel();
    let outcome = std::sync::Mutex::new(Some(outcome));
    let job_entered = Arc::clone(&entered);
    let job_release = Arc::clone(&release);
    let begin = admission(move |writer| {
        let entered = Arc::clone(&job_entered);
        let release = Arc::clone(&job_release);
        let outcome = outcome.lock().expect("lock").take().expect("one request");
        async move {
            // Simulate a host worker that may finish after the request future.
            let worker = tokio::spawn(async move {
                entered.notify_one();
                release.notified().await;
                let result =
                    writer.accept(Response::new(Bytes::from_static(b"late private reply")));
                outcome.send(result).expect("send");
            });
            worker.await.expect("worker");
            None
        }
    });
    let router = add_terminal_response_admission(router(), Some(begin), DEADLINE);
    let request = tokio::spawn(router.oneshot(http_request("POST", Version::HTTP_2)));
    timeout(DEADLINE, entered.notified())
        .await
        .expect("worker reached guard");
    request.abort();
    assert!(request.await.expect_err("cancellation").is_cancelled());
    release.notify_one();
    assert_eq!(
        timeout(DEADLINE, observed)
            .await
            .expect("deadline")
            .expect("outcome"),
        Err(HttpResponseWriteError::Closed)
    );
}

#[tokio::test]
async fn admission_capacity_is_bounded_before_minting_request_authority() {
    let active = Arc::new(AtomicUsize::new(0));
    let entered = Arc::new(Semaphore::new(0));
    let release = Arc::new(Semaphore::new(0));
    let job_count = Arc::clone(&active);
    let job_entered = Arc::clone(&entered);
    let job_release = Arc::clone(&release);
    let begin = admission(move |writer| {
        let (count, entered, release) = (
            Arc::clone(&job_count),
            Arc::clone(&job_entered),
            Arc::clone(&job_release),
        );
        async move {
            // Retain the writer until the simulated storage check completes.
            let _writer = writer;
            count.fetch_add(1, Ordering::Relaxed);
            entered.add_permits(1);
            release.acquire().await.expect("release").forget();
            None
        }
    });
    let router = add_terminal_response_admission(router(), Some(begin), DEADLINE);
    let requests: Vec<_> = (0..MAX_ACTIVE_ADMISSIONS)
        .map(|_| {
            tokio::spawn(
                router
                    .clone()
                    .oneshot(http_request("POST", Version::HTTP_2)),
            )
        })
        .collect();
    let slots = u32::try_from(MAX_ACTIVE_ADMISSIONS).expect("fixture limit");
    timeout(DEADLINE, entered.acquire_many(slots))
        .await
        .expect("workers entered")
        .expect("semaphore")
        .forget();
    let response = timeout(
        DEADLINE,
        router.oneshot(http_request("POST", Version::HTTP_2)),
    )
    .await
    .expect("no queue")
    .expect("response");
    assert!(response.extensions().get::<RequestToken>().is_none());
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(active.load(Ordering::Relaxed), MAX_ACTIVE_ADMISSIONS);
    release.add_permits(MAX_ACTIVE_ADMISSIONS);
    for request in requests {
        assert_eq!(
            request
                .await
                .expect("request completes")
                .expect("response")
                .status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }
}

#[tokio::test]
async fn accepted_bytes_keep_capacity_until_the_writer_drops_them() {
    let begin = admission(|writer| async move {
        writer
            .accept(Response::new(Bytes::from_static(b"bounded reply")))
            .expect("owned reply");
        None
    });
    let router = add_terminal_response_admission(router(), Some(begin), DEADLINE);
    let mut held = Vec::new();
    for _ in 0..MAX_ACTIVE_ADMISSIONS {
        let response = router
            .clone()
            .oneshot(http_request("POST", Version::HTTP_2))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        held.push(response);
    }
    let saturated = router
        .clone()
        .oneshot(http_request("POST", Version::HTTP_2))
        .await
        .expect("response");
    assert_eq!(saturated.status(), StatusCode::SERVICE_UNAVAILABLE);
    // Full in-flight bodies own their slots even after their authorizers return.
    drop(held);
    timeout(DEADLINE, async {
        loop {
            let response = router
                .clone()
                .oneshot(http_request("POST", Version::HTTP_2))
                .await
                .expect("response");
            if response.status() == StatusCode::OK {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("capacity is released");
}
