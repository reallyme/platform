// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use js_sys::{Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::{ReadableStream, ReadableStreamDefaultReader};
use zeroize::Zeroizing;

use super::deadline::{Deadline, EXCHANGE_TIMEOUT_MS};
use super::{Result, WorkerHttpErrorReason};

const MAXIMUM_BODY_FRAMES: usize = 65_536;

// Cancellation must survive Rust future destruction. The host-native Promise
// handler observes cleanup rejection without keeping a Rust closure alive.
#[wasm_bindgen(inline_js = r#"
export function cancel_reader(reader) {
  reader.cancel().catch(() => {});
  reader.releaseLock();
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    fn cancel_reader(reader: &ReadableStreamDefaultReader) -> std::result::Result<(), JsValue>;
}

struct ReaderLease {
    reader: ReadableStreamDefaultReader,
    finished: bool,
}

impl Drop for ReaderLease {
    fn drop(&mut self) {
        if self.finished {
            self.reader.release_lock();
        } else {
            // A failed cancellation cannot replace an existing error or turn
            // dropping a future into an exception across the FFI boundary.
            let _cleanup = cancel_reader(&self.reader);
        }
    }
}

pub(super) async fn read_bounded(
    stream: Option<ReadableStream>,
    maximum: usize,
) -> Result<Zeroizing<Vec<u8>>> {
    let deadline = Deadline::new(EXCHANGE_TIMEOUT_MS)?;
    read_with_deadline(stream, maximum, &deadline).await
}

pub(super) async fn read_with_deadline(
    stream: Option<ReadableStream>,
    maximum: usize,
    deadline: &Deadline,
) -> Result<Zeroizing<Vec<u8>>> {
    let Some(stream) = stream else {
        return Ok(Zeroizing::new(Vec::new()));
    };
    if stream.locked() {
        return Err(WorkerHttpErrorReason::BodyReadFailed);
    }
    let reader = stream
        .get_reader()
        .dyn_into::<ReadableStreamDefaultReader>()
        .map_err(|_| WorkerHttpErrorReason::BodyReadFailed)?;
    let mut lease = ReaderLease {
        reader,
        finished: false,
    };
    let result = read_chunks(&lease.reader, maximum, deadline).await;
    lease.finished = result.is_ok();
    result
}

async fn read_chunks(
    reader: &ReadableStreamDefaultReader,
    maximum: usize,
    deadline: &Deadline,
) -> Result<Zeroizing<Vec<u8>>> {
    let mut body = Zeroizing::new(Vec::new());
    body.try_reserve_exact(maximum)
        .map_err(|_| WorkerHttpErrorReason::AllocationFailed)?;
    let mut frames = 0_usize;
    loop {
        let next = deadline.wait(reader.read()).await?;
        let done = Reflect::get(&next, &JsValue::from_str("done"))
            .map_err(|_| WorkerHttpErrorReason::BodyReadFailed)?
            .as_bool()
            .ok_or(WorkerHttpErrorReason::BodyReadFailed)?;
        if done {
            return Ok(body);
        }
        // Ready empty frames can otherwise starve the event loop that fires
        // the deadline. Count frames independently of the body-byte budget.
        frames = frames
            .checked_add(1)
            .filter(|count| *count <= MAXIMUM_BODY_FRAMES)
            .ok_or(WorkerHttpErrorReason::BodyReadFailed)?;
        let value = Reflect::get(&next, &JsValue::from_str("value"))
            .map_err(|_| WorkerHttpErrorReason::BodyReadFailed)?
            .dyn_into::<Uint8Array>()
            .map_err(|_| WorkerHttpErrorReason::BodyReadFailed)?;
        let length =
            usize::try_from(value.length()).map_err(|_| WorkerHttpErrorReason::BodyTooLarge)?;
        let next_length = body
            .len()
            .checked_add(length)
            .ok_or(WorkerHttpErrorReason::BodyTooLarge)?;
        if next_length > maximum {
            return Err(WorkerHttpErrorReason::BodyTooLarge);
        }
        let start = body.len();
        body.resize(next_length, 0);
        let destination = body
            .get_mut(start..next_length)
            .ok_or(WorkerHttpErrorReason::BodyTooLarge)?;
        value.copy_to(destination);
    }
}
