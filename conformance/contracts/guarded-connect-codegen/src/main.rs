// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: AGPL-3.0-only
//
// Alternative commercial licensing is available from ReallyMe Technologies Limited.
// See LICENSE.md for details.

//! Select cleanup-aware transport ownership while retaining the pinned Connect ABI.

#![forbid(unsafe_code)]

mod adapt;
mod error;
mod protocol;

use buffa::Message;
use buffa_codegen::generated::compiler::CodeGeneratorResponse;
use error::ErrorReason;
use std::io::Write;

fn main() -> Result<(), ErrorReason> {
    let response = match protocol::generate() {
        Ok(response) => response,
        Err(error) => CodeGeneratorResponse {
            error: Some(error.message().into()),
            ..Default::default()
        },
    };
    let bytes = response
        .try_encode_to_vec()
        .map_err(|_| ErrorReason::Output)?;
    std::io::stdout()
        .lock()
        .write_all(&bytes)
        .map_err(|_| ErrorReason::Output)
}
