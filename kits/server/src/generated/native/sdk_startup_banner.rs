// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_startup_banner.proto. Do not edit.

/// Static, host-supplied startup banner content.
///
/// The runtime accepts only a `&'static str` so server composition keeps
/// ownership of the operator-facing text. It deliberately does not accept a
/// runtime-configured string: startup output must not become an unbounded or
/// secret-bearing configuration channel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StartupBanner {
    text: &'static str,
}

const _: fn(&'static str) -> StartupBanner = StartupBanner::new;

const _: fn(StartupBanner) -> &'static str = StartupBanner::text;

const _: fn(StartupBanner, ServiceEnvironment, LogFormat) -> bool =
    self::should_emit_startup_banner;
