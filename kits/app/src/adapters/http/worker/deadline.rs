// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{Result, WorkerHttpErrorReason};
use js_sys::{Array, Function, Promise};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;

pub(super) const EXCHANGE_TIMEOUT_MS: i32 = 30_000;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name = setTimeout)]
    fn set_timeout(callback: &Function, milliseconds: i32)
    -> std::result::Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = clearTimeout)]
    fn clear_timeout(id: &JsValue);
}

pub(super) struct Deadline {
    id: JsValue,
    _callback: Closure<dyn FnMut()>,
    fired: Rc<Cell<bool>>,
    promise: Promise,
}

impl Deadline {
    pub(super) fn new(milliseconds: i32) -> Result<Self> {
        Self::with_abort(milliseconds, None)
    }

    pub(super) fn with_abort(
        milliseconds: i32,
        abort: Option<web_sys::AbortController>,
    ) -> Result<Self> {
        if milliseconds <= 0 || milliseconds > EXCHANGE_TIMEOUT_MS {
            return Err(WorkerHttpErrorReason::InvalidRequest);
        }
        let fired = Rc::new(Cell::new(false));
        let mut callback = None;
        let mut handle = None;
        let mut failed = false;
        let promise = Promise::new(&mut |resolve, _reject| {
            let fired = Rc::clone(&fired);
            let abort = abort.clone();
            let function = Closure::<dyn FnMut()>::new(move || {
                fired.set(true);
                if let Some(abort) = &abort {
                    abort.abort();
                }
                // The native Promise resolver is host-provided and receives no
                // request data. A torn-down realm needs no further cleanup.
                let _settled = resolve.call0(&JsValue::UNDEFINED);
            });
            match function.as_ref().dyn_ref::<Function>() {
                Some(function) => match set_timeout(function, milliseconds) {
                    Ok(id) => handle = Some(id),
                    Err(_) => failed = true,
                },
                None => failed = true,
            }
            callback = Some(function);
        });
        match (handle, callback, failed) {
            (Some(id), Some(callback), false) => Ok(Self {
                id,
                _callback: callback,
                fired,
                promise,
            }),
            _ => Err(WorkerHttpErrorReason::FetchFailed),
        }
    }

    pub(super) async fn wait(&self, operation: Promise) -> Result<JsValue> {
        let pending = Array::new();
        pending.push(&operation);
        pending.push(&self.promise);
        let result = JsFuture::from(Promise::race(&pending)).await;
        if self.fired.get() {
            return Err(WorkerHttpErrorReason::Timeout);
        }
        result.map_err(|_| WorkerHttpErrorReason::BodyReadFailed)
    }
}

impl Drop for Deadline {
    fn drop(&mut self) {
        clear_timeout(&self.id);
    }
}
