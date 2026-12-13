// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{TestHttpErrorReason, TestResponse, body::SensitiveBody};
use axum::{
    Router,
    body::Body,
    http::{
        self, Method,
        header::{HeaderName, HeaderValue},
    },
};
use bytes::Bytes;
use http_body_util::BodyExt;
use serde::Serialize;
use std::{
    future::{Future, IntoFuture},
    pin::Pin,
    time::Duration,
};
use tower::ServiceExt;

/// A single HTTP exchange; sending returns typed transport failures.
pub struct TestRequest {
    router: Router,
    request: http::request::Builder,
    body: Option<SensitiveBody>,
    maximum: usize,
    timeout: Duration,
    error: Option<TestHttpErrorReason>,
}

impl TestRequest {
    pub(super) fn new(
        router: Router,
        method: Method,
        path: &str,
        maximum: usize,
        timeout: Duration,
    ) -> Self {
        let invalid = path.len() > 8_192;
        Self {
            router,
            request: http::Request::builder()
                .method(method)
                .uri(if invalid { "/" } else { path }),
            body: None,
            maximum,
            timeout,
            error: invalid.then_some(TestHttpErrorReason::InvalidRequest),
        }
    }

    /// Adds an HTTP header, preserving validation failures until dispatch.
    pub fn add_header<K, V>(mut self, name: K, value: V) -> Self
    where
        K: TryInto<HeaderName>,
        K::Error: Into<http::Error>,
        V: TryInto<HeaderValue>,
        V::Error: Into<http::Error>,
    {
        self.request = self.request.header(name, value);
        self
    }

    /// Replaces the request body with bounded bytes.
    pub fn bytes(mut self, value: impl AsRef<[u8]>) -> Self {
        let result = SensitiveBody::new(self.maximum).and_then(|mut body| {
            body.append(value.as_ref())?;
            Ok(body)
        });
        self.set_body(result);
        self
    }

    /// Encodes UTF-8 request text.
    pub fn text(self, value: impl AsRef<str>) -> Self {
        self.add_header(http::header::CONTENT_TYPE, "text/plain")
            .bytes(value.as_ref().as_bytes())
    }

    /// Serializes a JSON body without exceeding the configured body budget.
    pub fn json(mut self, value: &impl Serialize) -> Self {
        let result = SensitiveBody::new(self.maximum).and_then(|mut body| {
            serde_json::to_writer(&mut body, value).map_err(|error| {
                match error.io_error_kind() {
                    Some(std::io::ErrorKind::FileTooLarge) => TestHttpErrorReason::BodyTooLarge,
                    _ => TestHttpErrorReason::InvalidJson,
                }
            })?;
            Ok(body)
        });
        self.set_body(result);
        self.add_header(http::header::CONTENT_TYPE, "application/json")
    }

    fn set_body(&mut self, result: Result<SensitiveBody, TestHttpErrorReason>) {
        match result {
            Ok(body) => self.body = Some(body),
            Err(error) => {
                self.error.get_or_insert(error);
            }
        }
    }

    /// Executes the request and bounds the complete response stream by bytes and time.
    pub async fn send(self) -> Result<TestResponse, TestHttpErrorReason> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let body = self
            .body
            .map_or_else(Body::empty, |body| Body::from(Bytes::from_owner(body)));
        let mut request = self
            .request
            .body(body)
            .map_err(|_| TestHttpErrorReason::InvalidRequest)?;
        if !request.headers().contains_key(http::header::HOST) {
            let host = request.uri().authority().map_or(
                Ok(HeaderValue::from_static("localhost")),
                |authority| {
                    HeaderValue::from_str(authority.as_str())
                        .map_err(|_| TestHttpErrorReason::InvalidRequest)
                },
            )?;
            request.headers_mut().insert(http::header::HOST, host);
        }
        tokio::time::timeout(self.timeout, async move {
            let response = match self.router.oneshot(request).await {
                Ok(response) => response,
                Err(never) => match never {},
            };
            let (parts, mut stream) = response.into_parts();
            let mut body = SensitiveBody::new(self.maximum)?;
            let mut frames = 0_usize;
            while let Some(frame) = stream.frame().await {
                frames = frames
                    .checked_add(1)
                    .filter(|count| *count <= 65_536)
                    .ok_or(TestHttpErrorReason::FrameLimitExceeded)?;
                let frame = frame.map_err(|_| TestHttpErrorReason::ReadFailed)?;
                if let Some(data) = frame.data_ref() {
                    body.append(data)?;
                }
            }
            Ok(TestResponse::new(parts, Bytes::from_owner(body)))
        })
        .await
        .map_err(|_| TestHttpErrorReason::Timeout)?
    }
}

impl IntoFuture for TestRequest {
    type Output = Result<TestResponse, TestHttpErrorReason>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}
