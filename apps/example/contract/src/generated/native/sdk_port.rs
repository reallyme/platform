// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/example_sdk_port.proto. Do not edit.

/// Zero-sized marker for in-process example-port adapters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InProcessExamplePortDescriptor;

/// Object-safe future returned by example app ports.
pub type ExamplePortCall<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, ExampleContractError>> + Send + 'a>>;

/// Host-neutral example app port.
pub trait ExamplePort: Send + Sync {
    /// Calls the example hello use-case.
    fn hello(&self, request: HelloRequest) -> ExamplePortCall<'_, HelloResponse>;
}

const _: fn() -> Result<AppDownstreamPortDescriptor, reallyme_app_kit::AppKitError> =
    self::example_port_descriptor;
