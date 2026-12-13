// SPDX-FileCopyrightText: 2026 ReallyMe Technologies Limited
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use axum::body::Body;
use bytes::Bytes;
use http_body_util::BodyExt;
use tokio::time::{Instant, timeout_at};
use zeroize::Zeroizing;

use crate::error::RequestError;
use crate::limits::McpRequestLimit;

const MAX_BODY_FRAMES: usize = 65_536;
const MINIMUM_BODY_READ_TIMEOUT: Duration = Duration::from_millis(1);
const DEFAULT_BODY_READ_TIMEOUT: Duration = Duration::from_secs(30);
const MAXIMUM_BODY_READ_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Clone, Copy)]
pub(crate) struct BodyReadTimeout(Duration);

impl BodyReadTimeout {
    pub(crate) fn new(timeout: Duration) -> Option<Self> {
        (MINIMUM_BODY_READ_TIMEOUT..=MAXIMUM_BODY_READ_TIMEOUT)
            .contains(&timeout)
            .then_some(Self(timeout))
    }
}

impl Default for BodyReadTimeout {
    fn default() -> Self {
        Self(DEFAULT_BODY_READ_TIMEOUT)
    }
}

pub(crate) async fn collect(
    body: Body,
    limit: McpRequestLimit,
    timeout: BodyReadTimeout,
) -> Result<Zeroizing<Vec<u8>>, RequestError> {
    let maximum = usize::try_from(limit.bytes()).map_err(|_| RequestError::BodyLimit)?;
    let mut bytes = Zeroizing::new(Vec::new());
    // Reserve before reading so resizing never relocates sensitive data.
    bytes
        .try_reserve_exact(maximum)
        .map_err(|_| RequestError::Internal)?;
    let deadline = Instant::now()
        .checked_add(timeout.0)
        .ok_or(RequestError::Internal)?;
    timeout_at(deadline, read_frames(body, bytes, maximum, deadline))
        .await
        .map_err(|_| RequestError::BodyTimeout)?
}

async fn read_frames(
    mut body: Body,
    mut bytes: Zeroizing<Vec<u8>>,
    maximum: usize,
    deadline: Instant,
) -> Result<Zeroizing<Vec<u8>>, RequestError> {
    let mut frames = 0_usize;
    loop {
        let frame = body.frame().await;
        // A continuously ready stream can keep the outer timer from being
        // polled. Enforce the same deadline while consuming those frames.
        if Instant::now() >= deadline {
            return Err(RequestError::BodyTimeout);
        }
        let Some(frame) = frame else {
            return Ok(bytes);
        };
        // Body-byte limits do not constrain empty frames or trailers.
        frames = frames
            .checked_add(1)
            .filter(|count| *count <= MAX_BODY_FRAMES)
            .ok_or(RequestError::BodyFrameLimit)?;
        let frame = frame.map_err(|_| RequestError::InvalidJson)?;
        if let Ok(data) = frame.into_data() {
            let length = bytes
                .len()
                .checked_add(data.len())
                .ok_or(RequestError::BodyLimit)?;
            if length > maximum {
                return Err(RequestError::BodyLimit);
            }
            bytes.extend_from_slice(&data);
        }
    }
}

pub(crate) fn replay(bytes: Zeroizing<Vec<u8>>) -> Body {
    // RMCP gets the exact octets that passed preflight. The allocation is
    // cleared when the last transport reference to it is dropped.
    Body::from(Bytes::from_owner(ReplayedBody(bytes)))
}

struct ReplayedBody(Zeroizing<Vec<u8>>);

impl AsRef<[u8]> for ReplayedBody {
    fn as_ref(&self) -> &[u8] {
        self.0.as_slice()
    }
}
