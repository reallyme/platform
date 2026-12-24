// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_tailscale.proto. Do not edit.

/// Typed Tailscale resolver configuration error.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("Tailscale service resolver configuration failed")]
pub struct TailscaleResolverConfigError {
    reason: TailscaleResolverConfigErrorReason,
}

/// Resolver that maps a Tailscale Service locator to a stable MagicDNS URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailscaleServiceResolver {
    config: TailscaleServiceResolverConfig,
}

/// Low-cardinality Tailscale resolver configuration failure reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TailscaleResolverConfigErrorReason {
    /// A suffix is required to keep service names inside the tailnet domain.
    MissingDnsSuffix,
    /// MagicDNS suffix was malformed.
    InvalidDnsSuffix,
    /// Default or locator scheme was unsupported.
    InvalidScheme,
    /// Default or locator port was invalid.
    InvalidPort,
}

const _: fn(
    TailscaleServiceResolverConfigDocument,
) -> Result<TailscaleServiceResolver, TailscaleResolverConfigError> =
    TailscaleServiceResolver::from_document;

const _: fn(TailscaleResolverConfigError) -> TailscaleResolverConfigErrorReason =
    TailscaleResolverConfigError::reason;
