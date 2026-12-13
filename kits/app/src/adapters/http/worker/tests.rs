// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(target_arch = "wasm32")]

use super::{WorkerHttpErrorReason, body, deadline::Deadline};
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::ReadableStream;

#[wasm_bindgen(inline_js = r#"
export function make_stream(kind) {
  let pulls = 0;
  const state = { cancelled: false };
  state.stream = new ReadableStream({
    pull(controller) {
      pulls++;
      if (kind === 'overflow') controller.enqueue(new Uint8Array([1, 2, 3]));
      else if (kind === 'chunks') {
        if (pulls <= 2) controller.enqueue(new Uint8Array([1, 2, 3]));
        else controller.close();
      } else if (kind === 'invalid') controller.enqueue('not bytes');
      else if (kind === 'error') controller.error(new TypeError('test stream failure'));
      else if (kind === 'empty') controller.enqueue(new Uint8Array());
      else return new Promise(() => {});
    },
    cancel() { state.cancelled = true; }
  });
  return state;
}
export function stream_value(state) { return state.stream; }
export function was_cancelled(state) { return state.cancelled; }
export function is_locked(state) { return state.stream.locked; }
export function fake_fetch() {
  const state = { original: globalThis.fetch, aborted: false };
  globalThis.fetch = (_request, init) => {
    init.signal.addEventListener('abort', () => { state.aborted = true; });
    return new Promise(() => {});
  };
  return state;
}
export function restore_fetch(state) { globalThis.fetch = state.original; }
export function fetch_aborted(state) { return state.aborted; }
"#)]
extern "C" {
    fn make_stream(kind: &str) -> JsValue;
    fn stream_value(state: &JsValue) -> JsValue;
    fn was_cancelled(state: &JsValue) -> bool;
    fn is_locked(state: &JsValue) -> bool;
    fn fake_fetch() -> JsValue;
    fn restore_fetch(state: &JsValue);
    fn fetch_aborted(state: &JsValue) -> bool;
}

fn stream(state: &JsValue) -> ReadableStream {
    stream_value(state).dyn_into().expect("ReadableStream")
}

#[wasm_bindgen_test]
async fn exact_budget_accepts_chunked_body_and_releases_reader() {
    let state = make_stream("chunks");
    let bytes = body::read_bounded(Some(stream(&state)), 6)
        .await
        .expect("bounded body");
    assert_eq!(&*bytes, &[1, 2, 3, 1, 2, 3]);
    assert!(!is_locked(&state));
    assert!(!was_cancelled(&state));
}

#[wasm_bindgen_test]
async fn chunked_overflow_cancels_source_and_releases_reader() {
    let state = make_stream("overflow");
    assert_eq!(
        body::read_bounded(Some(stream(&state)), 5).await,
        Err(WorkerHttpErrorReason::BodyTooLarge)
    );
    assert!(was_cancelled(&state));
    assert!(!is_locked(&state));
}

#[wasm_bindgen_test]
async fn malformed_chunk_is_rejected_and_cancelled() {
    let state = make_stream("invalid");
    assert_eq!(
        body::read_bounded(Some(stream(&state)), 8).await,
        Err(WorkerHttpErrorReason::BodyReadFailed)
    );
    assert!(was_cancelled(&state));
    assert!(!is_locked(&state));
}

#[wasm_bindgen_test]
async fn failed_source_is_classified_without_retaining_exception() {
    let state = make_stream("error");
    assert_eq!(
        body::read_bounded(Some(stream(&state)), 8).await,
        Err(WorkerHttpErrorReason::BodyReadFailed)
    );
    assert!(!is_locked(&state));
}

#[wasm_bindgen_test]
async fn stalled_source_is_cancelled_at_whole_body_deadline() {
    let state = make_stream("stall");
    let deadline = Deadline::new(10).expect("deadline");
    assert_eq!(
        body::read_with_deadline(Some(stream(&state)), 8, &deadline).await,
        Err(WorkerHttpErrorReason::Timeout)
    );
    assert!(was_cancelled(&state));
    assert!(!is_locked(&state));
}

#[wasm_bindgen_test]
async fn ready_empty_frame_flood_cannot_starve_deadline_forever() {
    let state = make_stream("empty");
    assert_eq!(
        body::read_bounded(Some(stream(&state)), 8).await,
        Err(WorkerHttpErrorReason::BodyReadFailed)
    );
    assert!(was_cancelled(&state));
    assert!(!is_locked(&state));
}

#[wasm_bindgen_test]
async fn dropping_pending_body_cancels_source_and_releases_reader() {
    let state = make_stream("stall");
    let mut operation = Box::pin(body::read_bounded(Some(stream(&state)), 8));
    assert!(futures_util::poll!(operation.as_mut()).is_pending());
    assert!(is_locked(&state));
    drop(operation);
    assert!(was_cancelled(&state));
    assert!(!is_locked(&state));
}

#[wasm_bindgen_test]
async fn dropping_fetch_before_headers_aborts_host_request() {
    let state = fake_fetch();
    let request = web_sys::Request::new_with_str("https://example.reallyme.net").expect("request");
    let mut operation = Box::pin(super::fetch(&request));
    assert!(futures_util::poll!(operation.as_mut()).is_pending());
    drop(operation);
    let aborted = fetch_aborted(&state);
    restore_fetch(&state);
    assert!(aborted);
}

#[wasm_bindgen_test]
async fn already_locked_stream_returns_typed_error_without_stealing_reader() {
    let state = make_stream("stall");
    let stream = stream(&state);
    let reader = stream
        .get_reader()
        .dyn_into::<web_sys::ReadableStreamDefaultReader>()
        .expect("reader");
    assert_eq!(
        body::read_bounded(Some(stream), 8).await,
        Err(WorkerHttpErrorReason::BodyReadFailed)
    );
    assert!(is_locked(&state));
    assert!(!was_cancelled(&state));
    reader.release_lock();
}
