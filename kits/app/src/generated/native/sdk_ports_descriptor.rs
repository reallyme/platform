// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_ports_descriptor.proto. Do not edit.

/// Host-neutral app port descriptor.
///
/// Apps define which ports they require; app-kit defines the common descriptor
/// shape used by native hosts, Worker hosts, and tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPortDescriptor {
    name: AppPortName,
    required: bool,
}

const _: fn(AppPortName, bool) -> AppPortDescriptor = AppPortDescriptor::new;

const _: fn(&AppPortDescriptor) -> &AppPortName = AppPortDescriptor::name;

const _: fn(&AppPortDescriptor) -> bool = AppPortDescriptor::required;
