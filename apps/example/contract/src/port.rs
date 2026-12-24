// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::future::Future;
use std::pin::Pin;

use reallyme_app_kit::{AppDownstreamPortDescriptor, AppPortDescriptor, AppPortName};

use crate::{ExampleContractError, HelloRequest, HelloResponse};

include!("generated/native/sdk_port.rs");

/// Returns the standard in-process port descriptor for this contract.
pub fn example_port_descriptor()
-> Result<AppDownstreamPortDescriptor, reallyme_app_kit::AppKitError> {
    Ok(AppDownstreamPortDescriptor::new(AppPortDescriptor::new(
        AppPortName::new("example")?,
        true,
    )))
}
