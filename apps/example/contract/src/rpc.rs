// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Feature-neutral RPC identity metadata for the example app contract.
//!
//! App adapters must import these protobuf-derived constants from the contract
//! crate rather than from each other. That keeps Connect-only, gRPC-only,
//! native-server-only, and Worker builds independently composable.

pub use crate::generated::rpc::{
    EXAMPLE_HELLO_CONNECT_RPC_PATH, EXAMPLE_HELLO_RPC, EXAMPLE_HELLO_RPC_METHOD_NAME,
    EXAMPLE_HELLO_RPC_PATH, EXAMPLE_RPC_SERVICE_NAME, ExampleRpcMethodPath,
};

#[cfg(test)]
#[path = "rpc_tests.rs"]
mod tests;
