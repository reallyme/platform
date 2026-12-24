// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme.platform.native.v1.AppHttpRouteContract. Do not edit.

/// Host-neutral descriptor for an app-owned HTTP compatibility route.
///
/// API gateway and app adapters can use this descriptor to document which HTTP
/// paths expose a contract capability without treating HTTP/JSON as the
/// canonical internal model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppHttpRouteContract {
    route_template: &'static str,
    convention: AppHttpDtoConvention,
}
