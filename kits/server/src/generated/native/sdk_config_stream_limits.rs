// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_config_stream_limits.proto. Do not edit.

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

const _: fn(RuntimeConcurrencyLimit) -> StreamLimits = StreamLimits::for_listener;

type StreamLimitsNewSignature = fn(
    RuntimeConcurrencyLimit,
    Duration,
    Duration,
    Duration,
) -> Result<StreamLimits, StreamLimitErrorReason>;
const _: StreamLimitsNewSignature = StreamLimits::new;

const _: fn(StreamLimits) -> RuntimeConcurrencyLimit = StreamLimits::capacity;

const _: fn(StreamLimits) -> Duration = StreamLimits::lifetime;

const _: fn(StreamLimits) -> Duration = StreamLimits::idle;

const _: fn(StreamLimits) -> Duration = StreamLimits::stall;
