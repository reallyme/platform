// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/example_sdk_context.proto. Do not edit.

/// Host-neutral example app state.
pub type ExampleAppState = StandardAppState<ExampleAppConfig>;

/// Host-neutral example app core.
pub type ExampleAppCore = StandardAppCore<ExampleAppState>;

/// Shared app context used by all example app transport adapters.
pub type ExampleAppContext = StandardAppContext<ExampleAppCore, ExamplePorts>;

const _: fn(ExampleAppConfig, ExamplePorts) -> ExampleAppContext = self::new_context;

const _: fn(&ExampleAppConfigDocument, ExamplePorts) -> ExampleAppContext =
    self::context_from_config_document;
