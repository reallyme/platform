// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: AGPL-3.0-only
//
// Alternative commercial licensing is available from ReallyMe Technologies Limited.
// See LICENSE.md for details.

use crate::{adapt, error::ErrorReason};
use buffa::DecodeOptions;
use buffa_codegen::generated::compiler::{CodeGeneratorRequest, CodeGeneratorResponse};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use zeroize::Zeroizing;

const MAX_PLUGIN_BYTES: usize = 32 * 1024 * 1024;
const MAX_PLUGIN_READ: u64 = 32 * 1024 * 1024 + 1;

fn read_bounded(input: impl Read) -> Result<Zeroizing<Vec<u8>>, ErrorReason> {
    let mut bytes = Zeroizing::new(Vec::new());
    input
        .take(MAX_PLUGIN_READ)
        .read_to_end(&mut bytes)
        .map_err(|_| ErrorReason::Input)?;
    if bytes.len() > MAX_PLUGIN_BYTES {
        return Err(ErrorReason::InputLimit);
    }
    Ok(bytes)
}

pub fn generate() -> Result<CodeGeneratorResponse, ErrorReason> {
    let input = read_bounded(std::io::stdin().lock())?;
    let options = DecodeOptions::new().with_max_message_size(MAX_PLUGIN_BYTES);
    let request: CodeGeneratorRequest = options
        .decode_from_slice(&input)
        .map_err(|_| ErrorReason::Request)?;
    for file in &request.proto_file {
        if request
            .file_to_generate
            .iter()
            .any(|name| Some(name.as_str()) == file.name.as_deref())
        {
            for service in &file.service {
                if service
                    .method
                    .iter()
                    .any(|method| method.client_streaming.unwrap_or(false))
                {
                    return Err(ErrorReason::ClientStreaming);
                }
            }
        }
    }
    let mut child = Command::new("protoc-gen-connect-rust")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| ErrorReason::Generator)?;
    let sent = match child.stdin.take() {
        Some(mut stdin) => stdin.write_all(&input).map_err(|_| ErrorReason::Generation),
        None => Err(ErrorReason::Generation),
    };
    if sent.is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return Err(ErrorReason::Generation);
    }
    let output = match child.stdout.take() {
        Some(stdout) => read_bounded(stdout),
        None => Err(ErrorReason::Response),
    };
    if output.is_err() {
        let _ = child.kill();
    }
    let status = child.wait().map_err(|_| ErrorReason::Generation)?;
    let bytes = output?;
    if !status.success() {
        return Err(ErrorReason::Generation);
    }
    let mut response: CodeGeneratorResponse = options
        .decode_from_slice(&bytes)
        .map_err(|_| ErrorReason::Response)?;
    if response.error.is_some() {
        return Err(ErrorReason::Generation);
    }
    for file in &mut response.file {
        let content = file.content.as_mut().ok_or(ErrorReason::Response)?;
        let name = file.name.as_deref().ok_or(ErrorReason::Response)?;
        if name.ends_with(".__connect.rs") {
            *content = adapt::guarded(content)?;
        } else if !name.ends_with(".mod.rs") {
            return Err(ErrorReason::Contract);
        }
    }
    Ok(response)
}
