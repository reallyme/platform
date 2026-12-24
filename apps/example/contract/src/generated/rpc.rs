// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// @generated from protobuf descriptors. DO NOT EDIT.

/// Protobuf-derived RPC identity.
pub const EXAMPLE_PROTO_PACKAGE: &str = "reallyme.example.v1";
/// Protobuf-derived RPC identity.
pub const EXAMPLE_RPC_SERVICE_NAME: &str = "reallyme.example.v1.ExampleService";
/// Protobuf-derived RPC identity.
pub const EXAMPLE_HELLO_RPC_METHOD_NAME: &str = "Hello";
/// Protobuf-derived RPC identity.
pub const EXAMPLE_HELLO_RPC_PATH: &str = "/reallyme.example.v1.ExampleService/Hello";

/// Canonical RPC method path metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExampleRpcMethodPath {
    service_name: &'static str,
    method_name: &'static str,
    path: &'static str,
}

impl ExampleRpcMethodPath {
    /// Constructs static RPC path metadata.
    pub const fn new(
        service_name: &'static str,
        method_name: &'static str,
        path: &'static str,
    ) -> Self {
        Self {
            service_name,
            method_name,
            path,
        }
    }

    /// Returns the fully qualified protobuf service name.
    pub const fn service_name(self) -> &'static str {
        self.service_name
    }

    /// Returns the protobuf method name.
    pub const fn method_name(self) -> &'static str {
        self.method_name
    }

    /// Returns the canonical Connect/gRPC method path.
    pub const fn path(self) -> &'static str {
        self.path
    }
}

/// Backward-compatible Connect alias for the canonical RPC path.
pub const EXAMPLE_HELLO_CONNECT_RPC_PATH: &str = EXAMPLE_HELLO_RPC_PATH;

/// Canonical protobuf RPC method metadata.
pub const EXAMPLE_HELLO_RPC: ExampleRpcMethodPath = ExampleRpcMethodPath::new(
    EXAMPLE_RPC_SERVICE_NAME,
    EXAMPLE_HELLO_RPC_METHOD_NAME,
    EXAMPLE_HELLO_RPC_PATH,
);
