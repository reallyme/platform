// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::deadline::{Deadline, EXCHANGE_TIMEOUT_MS};
use super::{Headers, Result, WorkerHttpErrorReason, body};
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use zeroize::Zeroizing;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name = fetch)]
    fn host_fetch(
        request: &web_sys::Request,
        init: &web_sys::RequestInit,
    ) -> std::result::Result<js_sys::Promise, JsValue>;
}

/// A fetch response with a thirty-second whole-exchange deadline.
pub struct FetchResponse {
    inner: web_sys::Response,
    deadline: Deadline,
    _abort: AbortOnDrop,
}

impl FetchResponse {
    /// Returns the HTTP status.
    pub fn status_code(&self) -> u16 {
        self.inner.status()
    }

    /// Returns the response headers.
    pub fn headers(&self) -> Headers {
        Headers(self.inner.headers())
    }

    /// Reads bounded bytes within the original fetch deadline.
    pub async fn bytes(&mut self, maximum: usize) -> Result<Zeroizing<Vec<u8>>> {
        if self.inner.body_used() {
            return Err(WorkerHttpErrorReason::BodyReadFailed);
        }
        body::read_with_deadline(self.inner.body(), maximum, &self.deadline).await
    }
}

struct AbortOnDrop(web_sys::AbortController);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Sends through Fetch; dropping the response aborts unread network data.
pub async fn fetch(request: &web_sys::Request) -> Result<FetchResponse> {
    let abort = AbortOnDrop(
        web_sys::AbortController::new().map_err(|_| WorkerHttpErrorReason::FetchFailed)?,
    );
    let deadline = Deadline::with_abort(EXCHANGE_TIMEOUT_MS, Some(abort.0.clone()))?;
    let init = web_sys::RequestInit::new();
    init.set_signal(Some(&abort.0.signal()));
    let result = match host_fetch(request, &init) {
        Ok(promise) => deadline.wait(promise).await.and_then(|value| {
            value
                .dyn_into::<web_sys::Response>()
                .map_err(|_| WorkerHttpErrorReason::FetchFailed)
        }),
        Err(_) => Err(WorkerHttpErrorReason::FetchFailed),
    };
    match result {
        Ok(inner) => Ok(FetchResponse {
            inner,
            deadline,
            _abort: abort,
        }),
        Err(error) => Err(error),
    }
}
