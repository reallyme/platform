// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]
#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used))]

//! Contract crate for the example app.
//!
//! This crate owns app DTOs and host-neutral port traits. Runtime hosts and
//! BFFs may depend on this contract without depending on the example app
//! implementation.

mod application_error;
mod behavior_config;
mod config_document;
mod context;
mod custom_config;
mod descriptor;
/// Example app host-neutral DTOs.
pub mod dto;
/// Example app typed contract errors.
pub mod error;
/// Generated protobuf/Connect boundary.
pub mod generated;
/// Example app host-neutral port traits.
pub mod port;
mod ports;
/// Feature-neutral example app RPC metadata.
pub mod rpc;

pub use application_error::{ExampleAppError, ExampleAppErrorKind};
pub use behavior_config::ExampleAppConfig;
pub use config_document::{ExampleAppConfigDocument, parse_example_app_config_document};
pub use context::{
    ExampleAppContext, ExampleAppCore, ExampleAppState, context_from_config_document, new_context,
};
pub use custom_config::ExampleCustomConfig;
pub use descriptor::{
    EXAMPLE_APP_NAME, EXAMPLE_BACKGROUND_TASK_NAME, EXAMPLE_CLEANUP_HOOK_NAME,
    EXAMPLE_STARTUP_CHECK_NAME, example_app_descriptor, example_app_metadata,
};
pub use dto::{HelloRequest, HelloResponse};
pub use error::{ExampleContractError, ExampleContractErrorKind};
pub use port::{ExamplePort, ExamplePortCall, InProcessExamplePortDescriptor};
pub use ports::ExamplePorts;
pub use rpc::{
    EXAMPLE_HELLO_CONNECT_RPC_PATH, EXAMPLE_HELLO_RPC, EXAMPLE_HELLO_RPC_METHOD_NAME,
    EXAMPLE_HELLO_RPC_PATH, EXAMPLE_RPC_SERVICE_NAME, ExampleRpcMethodPath,
};
