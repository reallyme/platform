// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_webhook_relay.proto. Do not edit.

/// Nonblocking lookup of a provisioned destination for a verified dispatcher
/// and an application-selected method. Authorize both on every lookup.
/// Return the same Arc while the registration is live. Replacing or removing
/// it stops pending uploads and withholds replies still in flight. A delivery
/// already sent to the receiver cannot be recalled.
pub type WebhookDirectory = Arc<
    dyn Fn(&VerifiedClientCertificate, &'static str) -> Option<Arc<WebhookEndpoint>> + Send + Sync,
>;

const _: fn(&'static str, WebhookDirectory) -> MethodRouter = self::relay_route;
