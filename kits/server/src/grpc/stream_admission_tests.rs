// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{GrpcAdmission, GrpcTimeout};
use crate::config::{ConcurrencyLimitConfigField, RuntimeConcurrencyLimit, StreamLimits};
use std::time::Duration;
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
async fn subscription_lifetime_and_caller_deadline_are_independent_of_unary_capacity() {
    let limit =
        RuntimeConcurrencyLimit::new(1, ConcurrencyLimitConfigField::GrpcInFlightRequests).unwrap();
    let second = Duration::from_secs(1);
    let limits = StreamLimits::new(limit, second, second, second).unwrap();
    let admission = GrpcAdmission::new(limit, limits, None, None);
    let caller = GrpcTimeout::new(Duration::from_secs(3)).unwrap();
    let stream = admission.admit(true, Some(caller)).unwrap();
    let unary = admission.admit(false, Some(caller)).unwrap();
    assert_eq!(stream.deadline - Instant::now(), second);
    assert_eq!(unary.deadline - Instant::now(), caller.as_duration());
    assert!(admission.admit(false, None).is_none());
    assert!(admission.admit(true, None).is_none());
    drop(stream);
    let shorter = GrpcTimeout::new(Duration::from_millis(100)).unwrap();
    let stream = admission.admit(true, Some(shorter)).unwrap();
    assert_eq!(stream.deadline - Instant::now(), shorter.as_duration());
}
