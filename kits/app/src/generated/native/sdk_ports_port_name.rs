// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_ports_port_name.proto. Do not edit.

/// Validated app port name.
///
/// Ports are host-neutral downstream boundaries such as
/// `handle_policy_client` or `verification_client`. App-kit does not define
/// the concrete port traits because those belong to the app or domain layer.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AppPortName(String);

const _: fn(&AppPortName) -> &str = AppPortName::as_str;
