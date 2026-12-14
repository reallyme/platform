// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Collection for bounded, data-only RPC messages. Streaming codecs own
//! their own framing and must keep consuming the original body incrementally.

use std::error::Error;

use axum::body::Body;
use http_body_util::{BodyExt, LengthLimitError};
use tokio::time::{Instant, timeout_at};
use zeroize::Zeroizing;

use crate::config::{RequestBodyLimitBytes, RequestTimeout};

// Data length alone cannot bound the work of reading empty frames.
const MAX_BODY_FRAMES: usize = 65_536;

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

/// Collect one data-only message into a wiping buffer under a single deadline.
/// Use this for unary requests and subscriptions with exactly one request.
/// Never collect a client stream or a bidirectional stream this way.
///
/// # Errors
/// Rejects incomplete bodies, trailers, resource failures, and exhausted
/// deadlines, frame counts or byte budgets.
pub async fn read_bounded_body(
    body: Body,
    limit: RequestBodyLimitBytes,
    timeout: RequestTimeout,
) -> Result<Zeroizing<Vec<u8>>, BodyReadErrorReason> {
    let deadline = Instant::now()
        .checked_add(timeout.as_duration())
        .ok_or(BodyReadErrorReason::Resources)?;
    timeout_at(
        deadline,
        read_data_frames(body, limit.as_usize(), Some(deadline)),
    )
    .await
    .map_err(|_| BodyReadErrorReason::Timeout)?
}

// Listener middleware and outbound callbacks already have enclosing timers.
pub(crate) async fn read_data_frames(
    mut body: Body,
    maximum: usize,
    deadline: Option<Instant>,
) -> Result<Zeroizing<Vec<u8>>, BodyReadErrorReason> {
    let mut bytes = Zeroizing::new(Vec::new());
    let mut frames = 0_usize;
    loop {
        let frame = body.frame().await;
        // A continuously ready body need never yield to the outer timer.
        if deadline.is_some_and(|end| Instant::now() >= end) {
            return Err(BodyReadErrorReason::Timeout);
        }
        let Some(frame) = frame else {
            return Ok(bytes);
        };
        frames = frames
            .checked_add(1)
            .filter(|n| *n <= MAX_BODY_FRAMES)
            .ok_or(BodyReadErrorReason::FrameLimit)?;
        let data = frame
            .map_err(|error| {
                if error
                    .source()
                    .is_some_and(|source| source.is::<LengthLimitError>())
                {
                    BodyReadErrorReason::ByteLimit
                } else {
                    BodyReadErrorReason::Transport
                }
            })?
            .into_data()
            .map_err(|_| BodyReadErrorReason::Trailers)?;
        append(&mut bytes, &data, maximum)?;
    }
}

fn append(
    bytes: &mut Zeroizing<Vec<u8>>,
    data: &[u8],
    maximum: usize,
) -> Result<(), BodyReadErrorReason> {
    let length = bytes
        .len()
        .checked_add(data.len())
        .filter(|len| *len <= maximum)
        .ok_or(BodyReadErrorReason::ByteLimit)?;
    if length > bytes.capacity() {
        // Avoid reserving the entire route budget for each small request.
        // Reallocating a live vector can leave a plaintext prefix behind.
        let capacity = bytes
            .capacity()
            .checked_mul(2)
            .unwrap_or(maximum)
            .max(length)
            .min(maximum);
        let mut next = Zeroizing::new(Vec::new());
        next.try_reserve_exact(capacity)
            .map_err(|_| BodyReadErrorReason::Resources)?;
        next.extend_from_slice(bytes);
        *bytes = next;
    }
    bytes.extend_from_slice(data);
    Ok(())
}

#[cfg(test)]
#[path = "read_body_tests.rs"]
mod tests;
