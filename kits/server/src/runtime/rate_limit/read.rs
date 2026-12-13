// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::{Arc, OnceLock};

use thiserror::Error;

use crate::http::HttpRateLimitTierName;
use crate::runtime::{HttpRateLimitScope, HttpRateLimitTierPolicy};

use super::{OVERFLOW_SHARD_LIMIT, RateLimitRegistry};

/// Read-only access to the registry used by one native listener.
#[derive(Clone)]
pub struct RateLimitReader(Arc<OnceLock<Arc<RateLimitRegistry>>>);

/// Low-cardinality reasons a live rate-limit snapshot could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimitReadErrorReason {
    /// The runtime has not initialized the listener's registry.
    ListenerNotStarted,
    /// The live registry cannot safely produce a snapshot.
    StateUnavailable,
}

/// Typed error from a live rate-limit read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("rate-limit state unavailable: {reason:?}")]
pub struct RateLimitReadError {
    reason: RateLimitReadErrorReason,
}

impl RateLimitReadError {
    /// Returns the safe failure reason.
    pub const fn reason(self) -> RateLimitReadErrorReason {
        self.reason
    }
}

/// Aggregate state and policy of one configured rate-limit tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitTierSnapshot {
    policy: HttpRateLimitTierPolicy,
    effective_source_capacity: usize,
    retained_buckets: usize,
    overflow_buckets: usize,
}

impl RateLimitTierSnapshot {
    /// Returns the token bucket policy configured for the tier.
    pub const fn policy(self) -> HttpRateLimitTierPolicy {
        self.policy
    }

    /// Returns the tier's effective retained bucket capacity in this registry.
    pub const fn effective_source_capacity(self) -> usize {
        self.effective_source_capacity
    }

    /// Returns the number of currently retained primary buckets.
    pub const fn retained_buckets(self) -> usize {
        self.retained_buckets
    }

    /// Returns the number of currently retained overflow buckets.
    pub const fn overflow_buckets(self) -> usize {
        self.overflow_buckets
    }
}

impl RateLimitReader {
    pub(crate) fn unbound() -> Self {
        Self(Arc::new(OnceLock::new()))
    }

    pub(crate) fn bind(
        &self,
        policies: Arc<Vec<(HttpRateLimitTierName, HttpRateLimitTierPolicy)>>,
    ) -> Arc<RateLimitRegistry> {
        // Only the runtime can initialize the handle; the same registry is
        // then used for admission, reads, and periodic pruning.
        Arc::clone(
            self.0
                .get_or_init(|| Arc::new(RateLimitRegistry::new(policies))),
        )
    }

    /// Returns aggregate state for a configured tier without modifying its buckets.
    /// An unknown tier returns `None`. Callers must apply their own read authorization.
    pub fn read_tier(
        &self,
        tier: &HttpRateLimitTierName,
    ) -> Result<Option<RateLimitTierSnapshot>, RateLimitReadError> {
        self.0
            .get()
            .ok_or(RateLimitReadError {
                reason: RateLimitReadErrorReason::ListenerNotStarted,
            })?
            .read_tier(tier)
    }
}

impl RateLimitRegistry {
    fn read_tier(
        &self,
        tier: &HttpRateLimitTierName,
    ) -> Result<Option<RateLimitTierSnapshot>, RateLimitReadError> {
        let Some((index, policy)) = self.tier_policy(tier) else {
            return Ok(None);
        };
        let buckets = self.buckets.lock().map_err(|_| RateLimitReadError {
            reason: RateLimitReadErrorReason::StateUnavailable,
        })?;
        let source_cap =
            self.effective_source_caps
                .get(index)
                .copied()
                .ok_or(RateLimitReadError {
                    reason: RateLimitReadErrorReason::StateUnavailable,
                })?;
        let effective_source_capacity = match policy.scope() {
            HttpRateLimitScope::Shared => source_cap.min(1),
            HttpRateLimitScope::PerSource => source_cap,
        };
        // At most eight lookups under the admission lock, regardless of the
        // number of configured tiers or previously observed source identities.
        let overflow_buckets = (0..OVERFLOW_SHARD_LIMIT)
            .filter(|shard| buckets.overflow.contains_key(&(tier.clone(), *shard)))
            .count();
        Ok(Some(RateLimitTierSnapshot {
            policy,
            effective_source_capacity,
            retained_buckets: buckets.tier_len(tier),
            overflow_buckets,
        }))
    }
}
