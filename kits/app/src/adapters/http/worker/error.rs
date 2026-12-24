// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use thiserror::Error;
use wasm_bindgen::JsValue;

include!("../../../generated/native/sdk_adapters_http_worker_error.rs");

impl From<WorkerHttpErrorReason> for JsValue {
    fn from(reason: WorkerHttpErrorReason) -> Self {
        // Only a finite host failure code crosses FFI; exception text and
        // arbitrary JavaScript values can contain credentials or request data.
        let code: u32 = match reason {
            WorkerHttpErrorReason::InvalidRequest => 1,
            WorkerHttpErrorReason::InvalidResponse => 2,
            WorkerHttpErrorReason::BodyReadFailed => 3,
            WorkerHttpErrorReason::BodyTooLarge => 4,
            WorkerHttpErrorReason::AllocationFailed => 5,
            WorkerHttpErrorReason::SerializationFailed => 6,
            WorkerHttpErrorReason::FetchFailed => 7,
            WorkerHttpErrorReason::Timeout => 8,
        };
        JsValue::from(code)
    }
}
