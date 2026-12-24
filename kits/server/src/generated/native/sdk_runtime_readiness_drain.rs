// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_runtime_readiness_drain.proto. Do not edit.

/// Time allowed for traffic routers to observe NotReady before listeners drain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadinessDrainDelay(Duration);

/// Typed readiness propagation delay validation failure.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("invalid readiness drain delay")]
pub struct ReadinessDrainDelayError {
    reason: ReadinessDrainDelayErrorReason,
}

/// Invalid readiness propagation delay reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadinessDrainDelayErrorReason {
    /// The requested delay exceeds the bounded propagation window.
    ExceedsMaximum,
}

const _: fn(ReadinessDrainDelayError) -> ReadinessDrainDelayErrorReason =
    ReadinessDrainDelayError::reason;

const _: fn(Duration) -> Result<ReadinessDrainDelay, ReadinessDrainDelayError> =
    ReadinessDrainDelay::new;

const _: fn(ReadinessDrainDelay) -> Duration = ReadinessDrainDelay::as_duration;
