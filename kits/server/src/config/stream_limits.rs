// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Listener-wide budgets for long-lived response bodies.

use std::time::Duration;
use thiserror::Error;

use super::RuntimeConcurrencyLimit;

const MAX_DURATION: Duration = Duration::from_secs(86_400);

/// Per-listener stream capacity and progress deadlines.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StreamLimits {
    capacity: RuntimeConcurrencyLimit,
    lifetime: Duration,
    idle: Duration,
    stall: Duration,
}

/// Invalid stream deadline configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Error)]
pub enum StreamLimitErrorReason {
    /// All deadlines must be positive.
    #[error("zero stream deadline")]
    Zero,
    /// Each duration is bounded to one day.
    #[error("stream deadline above maximum")]
    AboveMaximum,
}

impl StreamLimits {
    /// Use a separate stream budget initially sized to the request limit.
    pub const fn for_listener(capacity: RuntimeConcurrencyLimit) -> Self {
        Self {
            capacity,
            lifetime: Duration::from_secs(600),
            idle: Duration::from_secs(120),
            stall: Duration::from_secs(30),
        }
    }

    /// Configure simultaneous streams, absolute lifetime, producer idle time
    /// and the maximum wait for downstream demand.
    pub fn new(
        capacity: RuntimeConcurrencyLimit,
        lifetime: Duration,
        idle: Duration,
        stall: Duration,
    ) -> Result<Self, StreamLimitErrorReason> {
        for duration in [lifetime, idle, stall] {
            if duration.is_zero() {
                return Err(StreamLimitErrorReason::Zero);
            }
            if duration > MAX_DURATION {
                return Err(StreamLimitErrorReason::AboveMaximum);
            }
        }
        Ok(Self {
            capacity,
            lifetime,
            idle,
            stall,
        })
    }

    /// Independent capacity for declared streaming operations.
    pub const fn capacity(self) -> RuntimeConcurrencyLimit {
        self.capacity
    }
    /// Absolute budget including handler execution.
    pub const fn lifetime(self) -> Duration {
        self.lifetime
    }
    /// Longest permitted silence while the client is requesting data.
    pub const fn idle(self) -> Duration {
        self.idle
    }
    /// Maximum interval without a downstream poll after a delivered frame.
    pub const fn stall(self) -> Duration {
        self.stall
    }
}
