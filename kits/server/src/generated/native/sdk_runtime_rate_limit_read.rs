// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_rate_limit_read.proto. Do not edit.

/// Typed error from a live rate-limit read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("rate-limit state unavailable: {reason:?}")]
pub struct RateLimitReadError {
    reason: RateLimitReadErrorReason,
}

/// Aggregate state and policy of one configured rate-limit tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitTierSnapshot {
    policy: HttpRateLimitTierPolicy,
    effective_source_capacity: usize,
    retained_buckets: usize,
    overflow_buckets: usize,
}

/// Low-cardinality reasons a live rate-limit snapshot could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimitReadErrorReason {
    /// The runtime has not initialized the listener's registry.
    ListenerNotStarted,
    /// The live registry cannot safely produce a snapshot.
    StateUnavailable,
}

const _: fn(RateLimitReadError) -> RateLimitReadErrorReason = RateLimitReadError::reason;

const _: fn(RateLimitTierSnapshot) -> HttpRateLimitTierPolicy = RateLimitTierSnapshot::policy;

const _: fn(RateLimitTierSnapshot) -> usize = RateLimitTierSnapshot::effective_source_capacity;

const _: fn(RateLimitTierSnapshot) -> usize = RateLimitTierSnapshot::retained_buckets;

const _: fn(RateLimitTierSnapshot) -> usize = RateLimitTierSnapshot::overflow_buckets;

const _: fn(
    &RateLimitReader,
    &HttpRateLimitTierName,
) -> Result<Option<RateLimitTierSnapshot>, RateLimitReadError> = RateLimitReader::read_tier;
