// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::http::HttpRateLimitTierName;

/// Native gRPC method-level runtime policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrpcMethodPolicy {
    method: String,
    streaming: bool,
    rate_limit_tier: Option<HttpRateLimitTierName>,
    max_request_message_bytes: Option<usize>,
}

impl GrpcMethodPolicy {
    /// Creates a typed method policy entry.
    pub fn new(
        method: String,
        rate_limit_tier: Option<HttpRateLimitTierName>,
        max_request_message_bytes: Option<usize>,
    ) -> Self {
        Self {
            method,
            streaming: false,
            rate_limit_tier,
            max_request_message_bytes,
        }
    }

    /// Reserve a subscription slot before invoking a long-lived handler.
    #[must_use]
    pub fn with_streaming(mut self) -> Self {
        self.streaming = true;
        self
    }

    /// Whether this method uses the listener's streaming capacity.
    pub const fn is_streaming(&self) -> bool {
        self.streaming
    }

    /// Returns the canonical gRPC method path.
    pub fn method(&self) -> &str {
        self.method.as_str()
    }

    /// Returns optional rate-limit tier hook.
    pub fn rate_limit_tier(&self) -> Option<&HttpRateLimitTierName> {
        self.rate_limit_tier.as_ref()
    }

    /// Returns optional per-method message-size cap.
    pub const fn max_request_message_bytes(&self) -> Option<usize> {
        self.max_request_message_bytes
    }
}
