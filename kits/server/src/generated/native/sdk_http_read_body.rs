// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

// Generated from reallyme/platform/sdk/v1/server_sdk_http_read_body.proto. Do not edit.

/// A bounded failure reading a single data-only HTTP body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum BodyReadErrorReason {
    /// The aggregate length exceeds a route or listener byte budget.
    #[error("body byte limit exceeded")]
    ByteLimit,
    /// More than 65,536 frames arrived, including empty frames.
    #[error("body frame limit exceeded")]
    FrameLimit,
    /// The adapter cannot preserve trailer semantics when replaying bytes.
    #[error("unexpected body trailers")]
    Trailers,
    /// Transport failed before a complete message was available.
    #[error("body read failed")]
    Transport,
    /// The whole-body deadline expired.
    #[error("body read deadline exceeded")]
    Timeout,
    /// The bounded buffer or deadline could not be created.
    #[error("body read resources unavailable")]
    Resources,
}
