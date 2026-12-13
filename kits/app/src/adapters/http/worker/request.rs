// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{Headers, Result, WorkerHttpErrorReason, body};
use zeroize::Zeroizing;

/// Methods distinguished by the Worker host's route policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// HTTP GET.
    Get,
    /// HTTP POST.
    Post,
    /// HTTP OPTIONS.
    Options,
    /// Another method, which the application route policy must reject or handle.
    Other,
}

/// An incoming Web request with a validated path and no application-domain state.
pub struct Request {
    inner: web_sys::Request,
    path: String,
    method: Method,
}

impl Request {
    /// Validates the host URL before making it available to route selection.
    pub fn from_web(inner: web_sys::Request) -> Result<Self> {
        let raw_url = inner.url();
        if raw_url.len() > 16_384 {
            return Err(WorkerHttpErrorReason::InvalidRequest);
        }
        let url = url::Url::parse(&raw_url).map_err(|_| WorkerHttpErrorReason::InvalidRequest)?;
        let method = match inner.method().as_str() {
            "GET" => Method::Get,
            "POST" => Method::Post,
            "OPTIONS" => Method::Options,
            _ => Method::Other,
        };
        Ok(Self {
            inner,
            path: url.path().to_owned(),
            method,
        })
    }

    /// Returns the validated request path.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns the method classification.
    pub const fn method(&self) -> Method {
        self.method
    }

    /// Borrows the host's header collection through a checked interface.
    pub fn headers(&self) -> Headers {
        Headers(self.inner.headers())
    }

    /// Consumes the body stream within an explicit byte budget.
    pub async fn bytes(&mut self, maximum: usize) -> Result<Zeroizing<Vec<u8>>> {
        if self.inner.body_used() {
            return Err(WorkerHttpErrorReason::BodyReadFailed);
        }
        body::read_bounded(self.inner.body(), maximum).await
    }
}
