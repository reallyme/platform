// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/app_sdk_ports_downstream.proto. Do not edit.

/// Host-neutral downstream port descriptor.
///
/// Downstream ports are app-owned outbound boundaries: another app, a remote
/// capability, or an external provider that the app calls through a typed
/// contract. The host supplies the concrete binding; this descriptor records
/// the required capability independently of its transport or deployment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDownstreamPortDescriptor {
    port: AppPortDescriptor,
}

const _: fn(AppPortDescriptor) -> AppDownstreamPortDescriptor = AppDownstreamPortDescriptor::new;

const _: fn(&AppDownstreamPortDescriptor) -> &AppPortDescriptor = AppDownstreamPortDescriptor::port;
